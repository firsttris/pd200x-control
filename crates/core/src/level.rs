//! The live level the microphone reports (register 0x2034, about 18 times a
//! second): current value, a peak that holds for a moment, and recording of
//! a stretch of values for the calibration.

use serde::Serialize;
use std::collections::{HashMap, VecDeque};
use std::time::{Duration, Instant};

/// Below this the meter shows silence.
pub const FLOOR_DB: f32 = -60.0;
/// From here on it counts as clipping.
const CLIPPING_DB: f32 = -1.0;
/// How long the peak marker stays.
const PEAK_HOLD: Duration = Duration::from_millis(1500);
/// A level older than this counts as no level (device gone or busy).
const STALE: Duration = Duration::from_millis(600);

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[serde(rename_all = "camelCase")]
pub struct Level {
    /// dBFS, [`FLOOR_DB`] … 0.
    pub current_db: f32,
    pub peak_db: f32,
    /// A value at or above −1 dBFS within the peak hold time.
    pub clipping: bool,
}

impl Level {
    pub const SILENT: Level = Level { current_db: FLOOR_DB, peak_db: FLOOR_DB, clipping: false };

    /// The level after the system volume, as apps get it. Silence stays silence.
    pub fn with_volume(self, volume_db: f32) -> Level {
        let shift = |db: f32| if db <= FLOOR_DB { FLOOR_DB } else { (db + volume_db).clamp(FLOOR_DB, 0.0) };
        let peak_db = shift(self.peak_db);
        Level { current_db: shift(self.current_db), peak_db, clipping: self.clipping || peak_db >= CLIPPING_DB }
    }
}

#[derive(Debug, Default)]
pub struct LevelMeter {
    recent: VecDeque<(Instant, f32)>,
    /// The recordings that run, by the number [`LevelMeter::start_capture`] gave them.
    captures: HashMap<u64, Vec<f32>>,
    next_capture: u64,
}

impl LevelMeter {
    pub fn push(&mut self, db: f32, now: Instant) {
        let db = db.clamp(FLOOR_DB, 0.0);
        self.recent.push_back((now, db));
        while self.recent.front().is_some_and(|(t, _)| now.duration_since(*t) > PEAK_HOLD) {
            self.recent.pop_front();
        }
        self.captures.values_mut().for_each(|c| c.push(db));
    }

    pub fn snapshot(&self, now: Instant) -> Level {
        let Some(&(last_at, current)) = self.recent.back() else { return Level::SILENT };
        if now.duration_since(last_at) > STALE {
            return Level::SILENT;
        }
        let held = self.recent.iter().filter(|(t, _)| now.duration_since(*t) <= PEAK_HOLD).map(|(_, db)| *db);
        let peak = held.clone().fold(FLOOR_DB, f32::max);
        Level { current_db: current, peak_db: peak, clipping: held.into_iter().any(|db| db >= CLIPPING_DB) }
    }

    /// Starts recording every value until [`LevelMeter::take_capture`] gets the returned number.
    /// Several can run: a cancelled level finder still listens when the next one starts.
    pub fn start_capture(&mut self) -> u64 {
        self.next_capture += 1;
        self.captures.insert(self.next_capture, Vec::new());
        self.next_capture
    }

    pub fn take_capture(&mut self, capture: u64) -> Vec<f32> {
        self.captures.remove(&capture).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn peak_holds_then_falls() {
        let t0 = Instant::now();
        let mut m = LevelMeter::default();
        m.push(-10.0, t0);
        m.push(-30.0, t0 + Duration::from_millis(100));
        let l = m.snapshot(t0 + Duration::from_millis(150));
        assert_eq!((l.current_db, l.peak_db, l.clipping), (-30.0, -10.0, false));

        // −10 dB is older than the hold time now, −30 dB is not
        m.push(-35.0, t0 + Duration::from_millis(1550));
        let l = m.snapshot(t0 + Duration::from_millis(1560));
        assert_eq!(l.peak_db, -30.0);
    }

    #[test]
    fn clipping_and_clamping() {
        let t0 = Instant::now();
        let mut m = LevelMeter::default();
        m.push(3.0, t0);
        m.push(-90.0, t0 + Duration::from_millis(50));
        let l = m.snapshot(t0 + Duration::from_millis(60));
        assert_eq!((l.current_db, l.peak_db, l.clipping), (FLOOR_DB, 0.0, true));
    }

    #[test]
    fn silent_when_nothing_arrives() {
        let t0 = Instant::now();
        let mut m = LevelMeter::default();
        assert_eq!(m.snapshot(t0), Level::SILENT);
        m.push(-12.0, t0);
        assert_eq!(m.snapshot(t0 + Duration::from_secs(1)), Level::SILENT);
    }

    #[test]
    fn capture_records_only_while_on() {
        let t0 = Instant::now();
        let mut m = LevelMeter::default();
        m.push(-20.0, t0);
        let capture = m.start_capture();
        m.push(-12.0, t0);
        m.push(-15.0, t0);
        assert_eq!(m.take_capture(capture), vec![-12.0, -15.0]);
        m.push(-11.0, t0);
        assert!(m.take_capture(capture).is_empty());
    }

    #[test]
    fn the_system_volume_moves_the_level_but_not_silence() {
        let device = Level { current_db: -30.0, peak_db: -21.5, clipping: false };
        let boosted = device.with_volume(12.5);
        assert_eq!((boosted.current_db, boosted.peak_db, boosted.clipping), (-17.5, -9.0, false));
        assert_eq!(device.with_volume(-31.4).peak_db, -52.9);
        assert!(Level { peak_db: -10.0, ..device }.with_volume(14.6).clipping);
        assert_eq!(Level::SILENT.with_volume(14.6), Level::SILENT);
    }
}
