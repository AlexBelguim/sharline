//! A film's pictures in time: a worker thread reads the file and decodes a few pictures ahead, [`Reel::at`] hands over
//! the one for the moment. A game too slow for every picture drops some; a decoder too slow holds the last one.

use super::av1::{Decoder, Ivf, Yuv};
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, TryRecvError, sync_channel};

/// What the worker sends: pictures in order, then the end (it hangs up), or why it stopped.
type Sent = Result<Picture, String>;

struct Picture {
    /// When it is shown (s).
    at: f64,
    yuv: Yuv,
}

pub struct Reel {
    /// (Locked only because a resource has to be `Sync`.)
    from: Mutex<Receiver<Sent>>,
    /// The next picture, not due yet.
    next: Option<Picture>,
    broken: Option<String>,
    /// The worker is done; the film ends here (s).
    done: bool,
    end: f64,
    rate: f64,
}

pub enum Next {
    Picture(Yuv),
    /// The one on the screen stays.
    Same,
    End,
}

impl Reel {
    pub fn open(path: PathBuf, threads: i32, ahead: usize) -> Reel {
        let (to, from) = sync_channel::<Sent>(ahead.max(1));
        let work = move || {
            let reel = || -> Result<(), String> {
                let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
                let mut decoder = Decoder::new(Ivf::new(bytes)?, threads)?;
                let rate = decoder.rate();
                let mut n = 0u32;
                while let Some(yuv) = decoder.next()? {
                    if to.send(Ok(Picture { at: n as f64 / rate, yuv })).is_err() {
                        return Ok(()); // nobody watches any more
                    }
                    n += 1;
                }
                if n == 0 { Err("the film is empty".into()) } else { Ok(()) }
            };
            if let Err(e) = reel() {
                let _ = to.send(Err(e));
            }
        };
        let broken = std::thread::Builder::new().name("film".into()).spawn(work).err().map(|e| e.to_string());
        Reel { from: Mutex::new(from), next: None, broken, done: false, end: 0.0, rate: 24.0 }
    }

    /// Take the next picture from the worker, if one is there.
    fn pull(&mut self) {
        if self.next.is_some() || self.done || self.broken.is_some() {
            return;
        }
        let got = self.from.get_mut().unwrap_or_else(|e| e.into_inner()).try_recv();
        match got {
            Ok(Ok(p)) => {
                if self.end > 0.0 {
                    self.rate = 1.0 / (p.at - (self.end - 1.0 / self.rate)).max(1e-3);
                }
                self.end = p.at + 1.0 / self.rate;
                self.next = Some(p);
            }
            Ok(Err(e)) => self.broken = Some(e),
            Err(TryRecvError::Empty) => {}
            Err(TryRecvError::Disconnected) => self.done = true,
        }
    }

    /// The first picture is there.
    pub fn ready(&mut self) -> bool {
        self.pull();
        self.next.is_some()
    }

    pub fn broken(&self) -> Option<&str> {
        self.broken.as_deref()
    }

    /// The picture for the moment `at` (s).
    pub fn at(&mut self, at: f64) -> Next {
        let mut due = None;
        loop {
            self.pull();
            match self.next.take_if(|p| p.at <= at) {
                Some(p) => due = Some(p.yuv),
                None => break,
            }
        }
        match due {
            Some(yuv) => Next::Picture(yuv),
            None if self.done && self.next.is_none() && at >= self.end => Next::End,
            None => Next::Same,
        }
    }
}
