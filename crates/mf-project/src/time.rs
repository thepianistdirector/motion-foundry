// SPDX-License-Identifier: AGPL-3.0-only
//! Exact integer rational timebase for Motion Foundry.
//!
//! Every edit position is an integer number of ticks against a project
//! timebase (default 60,000 ticks per second). Frame rates are exact
//! rationals, so frame-boundary arithmetic never drifts the way floating
//! point seconds do.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Default project timebase: 60,000 ticks per second.
///
/// It divides 24, 25, 30, 50 and 60 fps, and the NTSC rates 30000/1001 and
/// 60000/1001, into a whole number of ticks per frame.
pub const DEFAULT_TICKS_PER_SECOND: u32 = 60_000;

/// An exact rational frame rate, `num / den` frames per second.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FrameRate {
    pub num: u32,
    pub den: u32,
}

impl FrameRate {
    pub const FPS_24: Self = Self { num: 24, den: 1 };
    pub const FPS_25: Self = Self { num: 25, den: 1 };
    pub const FPS_30: Self = Self { num: 30, den: 1 };
    pub const FPS_50: Self = Self { num: 50, den: 1 };
    pub const FPS_60: Self = Self { num: 60, den: 1 };
    pub const FPS_29_97: Self = Self {
        num: 30_000,
        den: 1_001,
    };
    pub const FPS_59_94: Self = Self {
        num: 60_000,
        den: 1_001,
    };

    /// Rejects a zero numerator or denominator.
    pub fn validate(self) -> Result<(), TimeError> {
        if self.num == 0 || self.den == 0 {
            return Err(TimeError::InvalidFrameRate {
                num: self.num,
                den: self.den,
            });
        }
        Ok(())
    }
}

/// The project's tick rate: the unit of every timeline position and duration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Timebase {
    pub ticks_per_second: u32,
}

impl Default for Timebase {
    fn default() -> Self {
        Self {
            ticks_per_second: DEFAULT_TICKS_PER_SECOND,
        }
    }
}

impl Timebase {
    /// Rejects a zero tick rate.
    pub fn validate(self) -> Result<(), TimeError> {
        if self.ticks_per_second == 0 {
            return Err(TimeError::InvalidTimebase(self.ticks_per_second));
        }
        Ok(())
    }

    /// Exact ticks per frame, or an error when `fps` does not divide this
    /// timebase into a whole number of ticks.
    pub fn ticks_per_frame(self, fps: FrameRate) -> Result<u64, TimeError> {
        self.validate()?;
        fps.validate()?;
        // ticks/frame = ticks_per_second * den / num; u32 * u32 always fits u64.
        let scaled = u64::from(self.ticks_per_second) * u64::from(fps.den);
        let num = u64::from(fps.num);
        if !scaled.is_multiple_of(num) {
            return Err(TimeError::IncompatibleFrameRate {
                ticks_per_second: self.ticks_per_second,
                fps,
            });
        }
        Ok(scaled / num)
    }

    /// Converts a frame index to ticks.
    pub fn frames_to_ticks(self, frames: u64, fps: FrameRate) -> Result<u64, TimeError> {
        let tpf = self.ticks_per_frame(fps)?;
        frames.checked_mul(tpf).ok_or(TimeError::Overflow)
    }

    /// True when `ticks` falls exactly on a frame boundary of `fps`.
    pub fn is_frame_aligned(self, ticks: u64, fps: FrameRate) -> Result<bool, TimeError> {
        let tpf = self.ticks_per_frame(fps)?;
        Ok(ticks.is_multiple_of(tpf))
    }

    /// Converts whole seconds to ticks.
    pub fn seconds_to_ticks(self, seconds: u64) -> Result<u64, TimeError> {
        self.validate()?;
        seconds
            .checked_mul(u64::from(self.ticks_per_second))
            .ok_or(TimeError::Overflow)
    }
}

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum TimeError {
    #[error("timebase ticks_per_second must be greater than zero (got {0})")]
    InvalidTimebase(u32),
    #[error("frame rate must have a non-zero numerator and denominator (got {num}/{den})")]
    InvalidFrameRate { num: u32, den: u32 },
    #[error(
        "frame rate {}/{} does not divide timebase {ticks_per_second} into whole ticks per frame",
        fps.num,
        fps.den
    )]
    IncompatibleFrameRate {
        ticks_per_second: u32,
        fps: FrameRate,
    },
    #[error("integer tick calculation overflowed u64")]
    Overflow,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_timebase_is_sixty_thousand_ticks_per_second() {
        assert_eq!(Timebase::default().ticks_per_second, 60_000);
        assert_eq!(DEFAULT_TICKS_PER_SECOND, 60_000);
    }

    #[test]
    fn default_timebase_gives_whole_ticks_per_frame_for_supported_rates() {
        let tb = Timebase::default();
        for (fps, expected) in [
            (FrameRate::FPS_24, 2_500),
            (FrameRate::FPS_25, 2_400),
            (FrameRate::FPS_30, 2_000),
            (FrameRate::FPS_50, 1_200),
            (FrameRate::FPS_60, 1_000),
            (FrameRate::FPS_29_97, 2_002),
            (FrameRate::FPS_59_94, 1_001),
        ] {
            assert_eq!(tb.ticks_per_frame(fps), Ok(expected), "{fps:?}");
        }
    }

    #[test]
    fn rate_that_does_not_divide_the_timebase_is_rejected() {
        let tb = Timebase::default();
        let fps_23_976 = FrameRate {
            num: 24_000,
            den: 1_001,
        };
        assert_eq!(
            tb.ticks_per_frame(fps_23_976),
            Err(TimeError::IncompatibleFrameRate {
                ticks_per_second: 60_000,
                fps: fps_23_976,
            })
        );
        // A project may choose a timebase that fits the rate instead.
        let tb_120k = Timebase {
            ticks_per_second: 120_000,
        };
        assert_eq!(tb_120k.ticks_per_frame(fps_23_976), Ok(5_005));
    }

    #[test]
    fn zero_rates_are_invalid() {
        let zero_num = FrameRate { num: 0, den: 1 };
        let zero_den = FrameRate { num: 30, den: 0 };
        assert_eq!(
            zero_num.validate(),
            Err(TimeError::InvalidFrameRate { num: 0, den: 1 })
        );
        assert_eq!(
            zero_den.validate(),
            Err(TimeError::InvalidFrameRate { num: 30, den: 0 })
        );
        assert_eq!(FrameRate::FPS_30.validate(), Ok(()));

        let zero_tb = Timebase {
            ticks_per_second: 0,
        };
        assert_eq!(zero_tb.validate(), Err(TimeError::InvalidTimebase(0)));
        assert_eq!(
            zero_tb.ticks_per_frame(FrameRate::FPS_30),
            Err(TimeError::InvalidTimebase(0))
        );
        assert_eq!(
            zero_tb.seconds_to_ticks(1),
            Err(TimeError::InvalidTimebase(0))
        );
        assert_eq!(
            Timebase::default().ticks_per_frame(zero_den),
            Err(TimeError::InvalidFrameRate { num: 30, den: 0 })
        );
    }

    #[test]
    fn frame_positions_land_exactly_on_frame_boundaries() {
        let tb = Timebase::default();
        for fps in [FrameRate::FPS_24, FrameRate::FPS_30, FrameRate::FPS_29_97] {
            let tpf = tb.ticks_per_frame(fps).unwrap();
            // One hour of frames, the drift case floating point seconds fail.
            let frames = 3_600 * u64::from(fps.num) / u64::from(fps.den);
            let t = tb.frames_to_ticks(frames, fps).unwrap();
            assert_eq!(t, frames * tpf);
            assert_eq!(tb.is_frame_aligned(t, fps), Ok(true));
            assert_eq!(tb.is_frame_aligned(t + 1, fps), Ok(false));
            assert_eq!(tb.is_frame_aligned(t - 1, fps), Ok(false));
        }
        assert_eq!(tb.frames_to_ticks(0, FrameRate::FPS_30), Ok(0));
        assert_eq!(tb.seconds_to_ticks(60), Ok(3_600_000));
    }

    #[test]
    fn overflow_is_an_error_not_a_wrap() {
        let tb = Timebase::default();
        assert_eq!(
            tb.frames_to_ticks(u64::MAX, FrameRate::FPS_30),
            Err(TimeError::Overflow)
        );
        assert_eq!(tb.seconds_to_ticks(u64::MAX), Err(TimeError::Overflow));
        // The largest legal inputs still compute ticks per frame exactly.
        let max_tb = Timebase {
            ticks_per_second: u32::MAX,
        };
        let slow = FrameRate {
            num: 1,
            den: u32::MAX,
        };
        assert_eq!(
            max_tb.ticks_per_frame(slow),
            Ok(u64::from(u32::MAX) * u64::from(u32::MAX))
        );
    }

    #[test]
    fn serde_shape_is_stable_and_rejects_unknown_fields() {
        let json = serde_json::to_string(&FrameRate::FPS_29_97).unwrap();
        assert_eq!(json, r#"{"num":30000,"den":1001}"#);
        let tb: Timebase = serde_json::from_str(r#"{"ticks_per_second":60000}"#).unwrap();
        assert_eq!(tb, Timebase::default());
        assert!(serde_json::from_str::<FrameRate>(r#"{"num":30,"den":1,"fps":30.0}"#).is_err());
        assert!(
            serde_json::from_str::<Timebase>(r#"{"ticks_per_second":60000,"seconds":1}"#).is_err()
        );
    }
}
