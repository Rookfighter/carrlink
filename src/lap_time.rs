use std::{
    ops::{Add, Sub},
    time::Duration,
};

#[derive(Debug, Clone, Copy, Default)]
pub struct LapTime {
    msec: u32,
}

impl LapTime {
    pub fn from_milliseconds(msec: u32) -> Self {
        Self { msec }
    }

    pub fn milliseconds(&self) -> u32 {
        self.msec
    }
}

impl Add<Duration> for LapTime {
    type Output = Self;

    fn add(self, rhs: Duration) -> Self::Output {
        let rhs_millis = rhs.as_millis() as u32;
        Self {
            msec: self.msec + rhs_millis,
        }
    }
}

impl Sub<Duration> for LapTime {
    type Output = Self;

    fn sub(self, rhs: Duration) -> Self::Output {
        let rhs_millis = rhs.as_millis() as u32;
        Self {
            msec: self.msec - rhs_millis,
        }
    }
}

impl Sub<LapTime> for LapTime {
    type Output = Duration;

    fn sub(self, rhs: LapTime) -> Self::Output {
        let delta = self.msec - rhs.msec;
        Duration::from_millis(delta as u64)
    }
}
