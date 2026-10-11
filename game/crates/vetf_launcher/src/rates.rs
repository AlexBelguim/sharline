//! Transfer rates and ETAs for the UI, smoothed over a few seconds so the numbers don't flicker.
//!
//! A [`RateMeter`] is fed a running byte total a couple of times per second; its rate is the bytes moved
//! across the whole window divided by the window's length (a rolling average). A rate that has fallen to
//! zero shows as "—", and so does an ETA that can't be known.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

/// The smoothing window used across the launcher.
pub const WINDOW: Duration = Duration::from_secs(4);

#[derive(Clone, Debug)]
pub struct RateMeter {
    window: Duration,
    samples: VecDeque<(Instant, u64)>,
}

impl Default for RateMeter {
    fn default() -> Self {
        Self::new(WINDOW)
    }
}

impl RateMeter {
    pub fn new(window: Duration) -> Self {
        Self { window, samples: VecDeque::new() }
    }

    /// Record the running total (bytes so far) at `now`.
    pub fn record(&mut self, now: Instant, total: u64) {
        // A counter that went backwards (a restarted transfer) starts a fresh window.
        if self.samples.back().is_some_and(|(_, t)| total < *t) {
            self.samples.clear();
        }
        self.samples.push_back((now, total));
        // Keep one sample at or before the window start, so the average spans the full window.
        while self.samples.len() > 2 && now.saturating_duration_since(self.samples[1].0) >= self.window {
            self.samples.pop_front();
        }
    }

    /// Bytes per second over the window (0 until there is a fifth of a second of data).
    pub fn rate(&self) -> f64 {
        match (self.samples.front(), self.samples.back()) {
            (Some((t0, b0)), Some((t1, b1))) => {
                let dt = t1.saturating_duration_since(*t0).as_secs_f64();
                if dt < 0.2 { 0.0 } else { b1.saturating_sub(*b0) as f64 / dt }
            }
            _ => 0.0,
        }
    }
}

/// Time left at `bytes_per_sec`: zero when nothing is left, unknown (`None`) when nothing is moving.
pub fn eta(remaining: u64, bytes_per_sec: f64) -> Option<Duration> {
    if remaining == 0 {
        return Some(Duration::ZERO);
    }
    if bytes_per_sec < 1.0 {
        return None;
    }
    let secs = remaining as f64 / bytes_per_sec;
    (secs < 100.0 * 3600.0).then(|| Duration::from_secs_f64(secs.ceil()))
}

/// Share done, 0..=1 (an empty download counts as complete).
pub fn fraction(done: u64, total: u64) -> f32 {
    if total == 0 { 1.0 } else { (done.min(total) as f64 / total as f64) as f32 }
}

/// "12.3 MB/s", "0.42 MB/s", or "—" when nothing is moving.
pub fn format_rate(bytes_per_sec: f64) -> String {
    let mb = bytes_per_sec / 1e6;
    if bytes_per_sec < 1.0 {
        "—".to_string()
    } else if mb < 10.0 {
        format!("{mb:.2} MB/s")
    } else {
        format!("{mb:.1} MB/s")
    }
}

/// "740 KB", "12.3 MB", "1.24 GB".
pub fn format_bytes(bytes: u64) -> String {
    let b = bytes as f64;
    if b < 1e6 {
        format!("{:.0} KB", (b / 1e3).ceil())
    } else if b < 1e9 {
        format!("{:.1} MB", b / 1e6)
    } else {
        format!("{:.2} GB", b / 1e9)
    }
}

/// "—" (unknown), "done", "42 s", "3 min 05 s", "1 h 02 min".
pub fn format_eta(eta: Option<Duration>) -> String {
    let Some(eta) = eta else { return "—".to_string() };
    let s = eta.as_secs();
    if s == 0 {
        "done".to_string()
    } else if s < 60 {
        format!("{s} s")
    } else if s < 3600 {
        format!("{} min {:02} s", s / 60, s % 60)
    } else {
        format!("{} h {:02} min", s / 3600, (s / 60) % 60)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(base: Instant, ms: u64) -> Instant {
        base + Duration::from_millis(ms)
    }

    #[test]
    fn steady_transfer_gives_its_rate() {
        let t = Instant::now();
        let mut m = RateMeter::new(Duration::from_secs(4));
        assert_eq!(m.rate(), 0.0, "no data yet");
        for i in 0..=20 {
            m.record(at(t, i * 500), i * 1_000_000); // 1 MB every 0.5 s
        }
        assert!((m.rate() - 2_000_000.0).abs() < 1.0, "{}", m.rate());
        assert_eq!(format_rate(m.rate()), "2.00 MB/s");
    }

    #[test]
    fn a_burst_is_smoothed_over_the_window() {
        let t = Instant::now();
        let mut m = RateMeter::new(Duration::from_secs(4));
        let mut total = 0;
        for i in 0..=8 {
            m.record(at(t, i * 500), total);
        }
        // 10 MB arrive in one half-second step: 20 MB/s for an instant, ~2.5 MB/s averaged over 4 s.
        total += 10_000_000;
        m.record(at(t, 4500), total);
        let r = m.rate();
        assert!(r > 2_000_000.0 && r < 3_000_000.0, "smoothed rate {r}");
        // The window keeps one sample at or before its start: about 4 s of history.
        assert!(m.samples.len() <= 10);
    }

    #[test]
    fn a_stopped_transfer_falls_to_zero_and_shows_a_dash() {
        let t = Instant::now();
        let mut m = RateMeter::new(Duration::from_secs(4));
        m.record(at(t, 0), 0);
        m.record(at(t, 500), 5_000_000);
        assert!(m.rate() > 0.0);
        for i in 2..=12 {
            m.record(at(t, i * 500), 5_000_000);
        }
        assert_eq!(m.rate(), 0.0);
        assert_eq!(format_rate(m.rate()), "—");
        assert_eq!(format_eta(eta(1_000, m.rate())), "—", "no rate, no ETA");
    }

    #[test]
    fn counter_reset_starts_fresh() {
        let t = Instant::now();
        let mut m = RateMeter::default();
        m.record(at(t, 0), 9_000_000);
        m.record(at(t, 500), 10_000_000);
        m.record(at(t, 1000), 100);
        assert_eq!(m.rate(), 0.0);
    }

    #[test]
    fn eta_and_completion() {
        assert_eq!(eta(10_000_000, 2_000_000.0), Some(Duration::from_secs(5)));
        assert_eq!(eta(0, 0.0), Some(Duration::ZERO), "nothing left is complete even with no rate");
        assert_eq!(format_eta(eta(0, 5.0)), "done");
        assert_eq!(eta(5, 0.0), None);
        assert_eq!(format_eta(Some(Duration::from_secs(42))), "42 s");
        assert_eq!(format_eta(Some(Duration::from_secs(185))), "3 min 05 s");
        assert_eq!(format_eta(Some(Duration::from_secs(3720))), "1 h 02 min");
        assert_eq!(fraction(50, 200), 0.25);
        assert_eq!(fraction(300, 200), 1.0);
        assert_eq!(fraction(0, 0), 1.0);
    }

    #[test]
    fn sizes() {
        assert_eq!(format_bytes(740_000), "740 KB");
        assert_eq!(format_bytes(12_340_000), "12.3 MB");
        assert_eq!(format_bytes(1_240_000_000), "1.24 GB");
        assert_eq!(format_rate(15_000_000.0), "15.0 MB/s");
    }
}
