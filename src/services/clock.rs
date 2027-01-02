use std::ffi::{c_char, c_int, c_long};
use std::mem;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::Service;

/// the local time of day, updated when the second changes
#[derive(Default)]
pub struct Clock {
    hour: u8,
    minute: u8,
    second: u8,
}

impl Service for Clock {
    fn new() -> Self {
        let mut clock = Self::default();

        clock.read_now();

        clock
    }

    // wakes on the second, not on a fixed poll, so the shown second changes right away
    fn listen() {
        loop {
            thread::sleep(until_next_second());

            let mut clock = Self::write();

            if !clock.update() {
                clock.quiet();
            }
        }
    }

    fn update(&mut self) -> bool {
        let before = (self.hour, self.minute, self.second);

        self.read_now();

        (self.hour, self.minute, self.second) != before
    }
}

impl Clock {
    /// hours since midnight, 0 to 23
    pub fn hour(&self) -> u8 {
        self.hour
    }

    /// minutes past the hour, 0 to 59
    pub fn minute(&self) -> u8 {
        self.minute
    }

    /// seconds past the minute, 0 to 59
    pub fn second(&self) -> u8 {
        self.second
    }

    fn read_now(&mut self) {
        let seconds = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs() as c_long;

        let mut tm: Tm = unsafe { mem::zeroed() };

        // localtime_r applies the machine's timezone and fills in the local fields
        let local = unsafe { localtime_r(&seconds, &mut tm) };

        if local.is_null() {
            return;
        }

        self.hour = tm.tm_hour as u8;
        self.minute = tm.tm_min as u8;
        self.second = tm.tm_sec as u8;
    }
}

// glibc's struct tm, the layout localtime_r fills in
#[repr(C)]
struct Tm {
    tm_sec: c_int,
    tm_min: c_int,
    tm_hour: c_int,
    tm_mday: c_int,
    tm_mon: c_int,
    tm_year: c_int,
    tm_wday: c_int,
    tm_yday: c_int,
    tm_isdst: c_int,
    tm_gmtoff: c_long,
    tm_zone: *const c_char,
}

unsafe extern "C" {
    fn localtime_r(time: *const c_long, result: *mut Tm) -> *mut Tm;
}

// the time left until the clock ticks over to the next second
fn until_next_second() -> Duration {
    let since = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();

    let elapsed = Duration::from_nanos(u64::from(since.subsec_nanos()));

    Duration::from_secs(1) - elapsed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waits_until_the_next_second() {
        let wait = until_next_second();

        assert!(wait > Duration::ZERO && wait <= Duration::from_secs(1));
    }
}
