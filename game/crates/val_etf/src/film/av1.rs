//! AV1 decoding for the films ([`super`]): the only unsafe code around `rav1d`, whose interface is dav1d's C one.
//! [`Decoder::next`] hands out one picture at a time as plain bytes.

use std::mem::MaybeUninit;
use std::ptr::NonNull;

use rav1d::include::dav1d::data::Dav1dData;
use rav1d::include::dav1d::dav1d::{Dav1dContext, Dav1dSettings};
use rav1d::include::dav1d::headers::DAV1D_PIXEL_LAYOUT_I420;
use rav1d::include::dav1d::picture::Dav1dPicture;
use rav1d::src::lib::{
    dav1d_close, dav1d_data_create, dav1d_data_unref, dav1d_default_settings, dav1d_get_picture, dav1d_open,
    dav1d_picture_unref, dav1d_send_data,
};

/// One decoded picture, 8 bits, 4:2:0, rows packed without padding.
pub struct Yuv {
    pub width: u32,
    pub height: u32,
    pub y: Vec<u8>,
    pub u: Vec<u8>,
    pub v: Vec<u8>,
}

/// The film's compressed pictures: an IVF file, checked as it is read.
pub struct Ivf {
    bytes: Vec<u8>,
    at: usize,
    /// Pictures a second.
    pub rate: f64,
}

impl Ivf {
    pub fn new(bytes: Vec<u8>) -> Result<Self, String> {
        let u16_at = |i: usize| u16::from_le_bytes([bytes[i], bytes[i + 1]]);
        let u32_at = |i: usize| u32::from_le_bytes([bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]]);
        if bytes.len() < 32 || &bytes[0..4] != b"DKIF" || &bytes[8..12] != b"AV01" {
            return Err("not an AV1 film in an IVF file".into());
        }
        let (width, height) = (u16_at(12), u16_at(14));
        let (num, den) = (u32_at(16), u32_at(20));
        if width == 0 || height == 0 || num == 0 || den == 0 {
            return Err("the film's header has a zero in it".into());
        }
        let at = u16_at(6) as usize;
        Ok(Self { at, rate: num as f64 / den as f64, bytes })
    }

    /// The next compressed picture; None at the end, or where the file is cut short.
    fn packet(&mut self) -> Option<&[u8]> {
        let head = self.bytes.get(self.at..self.at + 12)?;
        let size = u32::from_le_bytes([head[0], head[1], head[2], head[3]]) as usize;
        let from = self.at + 12;
        let to = from.checked_add(size)?;
        let data = self.bytes.get(from..to)?;
        self.at = to;
        Some(data)
    }
}

/// dav1d's "nothing now" answer (EAGAIN), as it hands it back.
const AGAIN: i32 = -11;

pub struct Decoder {
    ctx: Option<Dav1dContext>,
    ivf: Ivf,
    /// Compressed bytes the decoder has not taken yet.
    data: Dav1dData,
    ended: bool,
}

impl Decoder {
    pub fn new(ivf: Ivf, threads: i32) -> Result<Self, String> {
        let mut settings = MaybeUninit::<Dav1dSettings>::uninit();
        let mut ctx = None;
        // SAFETY: both pointers are to live locals, and the settings are filled in before they are read.
        let done = unsafe {
            dav1d_default_settings(NonNull::new_unchecked(settings.as_mut_ptr()));
            let mut settings = settings.assume_init();
            settings.n_threads = threads;
            settings.max_frame_delay = threads.min(4);
            dav1d_open(NonNull::new(&mut ctx), NonNull::new(&mut settings))
        };
        if done.0 != 0 || ctx.is_none() {
            return Err(format!("the film decoder did not start ({})", done.0));
        }
        Ok(Self { ctx, ivf, data: Dav1dData::default(), ended: false })
    }

    pub fn rate(&self) -> f64 {
        self.ivf.rate
    }

    /// The next picture, None after the last one.
    pub fn next(&mut self) -> Result<Option<Yuv>, String> {
        loop {
            if self.data.sz == 0 && !self.ended {
                match self.ivf.packet() {
                    Some([]) => continue,
                    Some(packet) => {
                        // SAFETY: `data` is a live, empty Dav1dData. The buffer it hands back holds `packet.len()`
                        // bytes and is ours alone until it is sent.
                        unsafe {
                            let to = dav1d_data_create(NonNull::new(&mut self.data), packet.len());
                            if to.is_null() {
                                return Err("no memory for the film".into());
                            }
                            std::ptr::copy_nonoverlapping(packet.as_ptr(), to, packet.len());
                        }
                    }
                    None => self.ended = true,
                }
            }
            if self.data.sz > 0 {
                // SAFETY: the context is open until drop, and `data` was made by dav1d_data_create.
                let sent = unsafe { dav1d_send_data(self.ctx, NonNull::new(&mut self.data)) };
                if sent.0 != 0 && sent.0 != AGAIN {
                    return Err(format!("the film is broken ({})", sent.0));
                }
            }
            let mut pic = Dav1dPicture::default();
            // SAFETY: as above, and `pic` is a live, empty picture.
            let got = unsafe { dav1d_get_picture(self.ctx, NonNull::new(&mut pic)) };
            match got.0 {
                0 => {
                    let yuv = copy(&pic);
                    // SAFETY: the picture came from dav1d_get_picture and is not used after this.
                    unsafe { dav1d_picture_unref(NonNull::new(&mut pic)) };
                    return yuv.map(Some);
                }
                AGAIN if self.ended && self.data.sz == 0 => return Ok(None),
                AGAIN => {}
                e => return Err(format!("the film is broken ({e})")),
            }
        }
    }
}

fn copy(pic: &Dav1dPicture) -> Result<Yuv, String> {
    if pic.p.bpc != 8 || pic.p.layout != DAV1D_PIXEL_LAYOUT_I420 || pic.p.w <= 0 || pic.p.h <= 0 {
        return Err("the film has to be 8 bits, 4:2:0".into());
    }
    let (w, h) = (pic.p.w as usize, pic.p.h as usize);
    let plane = |i: usize, w: usize, h: usize| -> Result<Vec<u8>, String> {
        let from = pic.data[i].ok_or("the film's picture is empty")?.as_ptr() as *const u8;
        let stride = pic.stride[i.min(1)];
        let mut out = Vec::with_capacity(w * h);
        for row in 0..h {
            // SAFETY: the decoder's planes hold `h` rows of at least `w` bytes, `stride` apart, for as long as the
            // picture is held, which is until after this copy.
            out.extend_from_slice(unsafe { std::slice::from_raw_parts(from.offset(row as isize * stride), w) });
        }
        Ok(out)
    };
    let (cw, ch) = (w.div_ceil(2), h.div_ceil(2));
    Ok(Yuv { width: w as u32, height: h as u32, y: plane(0, w, h)?, u: plane(1, cw, ch)?, v: plane(2, cw, ch)? })
}

impl Drop for Decoder {
    fn drop(&mut self) {
        // SAFETY: both were made by the decoder and are dropped once, here.
        unsafe {
            dav1d_data_unref(NonNull::new(&mut self.data));
            dav1d_close(NonNull::new(&mut self.ctx));
        }
    }
}
