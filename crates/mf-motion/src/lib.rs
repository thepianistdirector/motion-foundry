// SPDX-License-Identifier: AGPL-3.0-only
//! Scalar channels for title parameters, transforms and gain.
//! All ticks use the caller's project timebase. A key owns the curve
//! leading to its successor. Outside the key range we hold the nearest value.

#[derive(Debug, Clone, Copy)]
pub enum Curve {
    Hold,
    Linear,
    /// Unit endpoints. Control x is time, y is progress and may overshoot.
    Bezier {
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
    },
    /// Damped oscillation with two cycles and eight decay constants.
    /// Overshoot can exceed both keys, including negative gain. Callers
    /// enforce channel limits such as opacity in [0, 1] after sampling.
    /// Clamp to the exact target from this offset within the segment.
    Spring {
        settle_ticks: u64,
    },
}

#[derive(Debug, Clone, Copy)]
pub struct Key {
    pub tick: u64,
    pub value: f64,
    pub curve: Curve,
}

/// Indices are zero-based. Order identifies the later key.
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    Empty,
    /// The sample rate and project timebase must both be positive.
    Clock,
    Order(usize),
    Value(usize),
    Curve(usize),
}

#[derive(Debug)]
pub struct Channel(Vec<Key>);
impl Channel {
    pub fn new(keys: Vec<Key>) -> Result<Self, Error> {
        if keys.is_empty() {
            return Err(Error::Empty);
        }
        for (i, k) in keys.iter().enumerate() {
            if !k.value.is_finite() {
                return Err(Error::Value(i));
            }
            let next = keys.get(i + 1);
            if next.is_some_and(|n| n.tick <= k.tick) {
                return Err(Error::Order(i + 1));
            }
            let valid = match k.curve {
                Curve::Bezier { x1, y1, x2, y2 } => {
                    (0.0..=1.).contains(&x1)
                        && (0.0..=1.).contains(&x2)
                        && y1.is_finite()
                        && y2.is_finite()
                }
                Curve::Spring { settle_ticks } => {
                    settle_ticks > 0 && next.is_none_or(|n| settle_ticks <= n.tick - k.tick)
                }
                _ => true,
            };
            if !valid {
                return Err(Error::Curve(i));
            }
        }
        Ok(Self(keys))
    }

    /// Interpolate after subtracting the integer origin. Exact keyframe
    /// values never go through the interpolation math.
    pub fn at(&self, tick: u64) -> f64 {
        self.evaluate(tick, 0, 1)
    }

    /// Evaluate a gain channel at a zero-based PCM sample. Keep keys in
    /// project ticks. Split absolute time into whole ticks and a remainder
    /// before interpolation so seeking never accumulates rounding error.
    pub fn at_sample(
        &self,
        sample: u64,
        rate_hz: u32,
        ticks_per_second: u32,
    ) -> Result<f64, Error> {
        if rate_hz == 0 || ticks_per_second == 0 {
            return Err(Error::Clock);
        }
        let time = u128::from(sample) * u128::from(ticks_per_second);
        let rate = u128::from(rate_hz);
        let Ok(tick) = u64::try_from(time / rate) else {
            // Beyond every representable key, including the final hold.
            return Ok(self.at(u64::MAX));
        };
        Ok(self.evaluate(tick, (time % rate) as u32, rate_hz))
    }

    fn evaluate(&self, tick: u64, remainder: u32, rate: u32) -> f64 {
        let i = self.0.partition_point(|k| k.tick <= tick);
        if i == 0 {
            return self.0[0].value;
        }
        let a = self.0[i - 1];
        if (tick == a.tick && remainder == 0) || i == self.0.len() {
            return a.value;
        }
        let b = self.0[i];
        if a.value == b.value {
            return a.value;
        }
        let dt = tick - a.tick;
        let fraction = f64::from(remainder) / f64::from(rate);
        let span = (b.tick - a.tick) as f64;
        let elapsed = dt as f64 + fraction;
        let remaining = (b.tick - tick) as f64 - fraction;
        let t = elapsed / span;
        let progress = match a.curve {
            Curve::Hold => return a.value,
            Curve::Linear => {
                // Express both distances in the same integral sub-tick units.
                let elapsed = u128::from(dt) * u128::from(rate) + u128::from(remainder);
                let total = u128::from(b.tick - a.tick) * u128::from(rate);
                return linear(a.value, b.value, elapsed, total);
            }
            Curve::Bezier { x1, y1, x2, y2 } => {
                // Near the midpoint, subtract the integer origin before
                // converting to f64. Keep small control offsets separate
                // from 1/2 even when the time derivative almost vanishes.
                let centered = (0.25..=0.75).contains(&t);
                let twice_offset = i128::from(dt) - i128::from(b.tick - tick);
                let mid_target = (0.5 * twice_offset as f64 + fraction) / span;
                // Reflect only near the tail, where x can round to 1 early.
                let reverse = !centered && remaining < elapsed;
                let (x1, x2, target) = if reverse {
                    (1. - x2, 1. - x1, remaining / span)
                } else {
                    (x1, x2, t)
                };
                let (mut lo, mut hi) = (0., 1.);
                for _ in 0..60 {
                    let u = (lo + hi) * 0.5;
                    let residual = if centered {
                        // x(u) - 1/2 is the cubic for controls (1,0)
                        // plus the two Bernstein-weighted perturbations.
                        let h = u - 0.5;
                        let v = 1. - u;
                        4. * h * h * h + 3. * u * v * (u * x2 - v * (1. - x1)) - mid_target
                    } else {
                        cubic(u, x1, x2) - target
                    };
                    if residual == 0. {
                        lo = u;
                        hi = u;
                        break;
                    }
                    if residual < 0. {
                        lo = u
                    } else {
                        hi = u
                    }
                }
                let u = (lo + hi) * 0.5;
                if reverse {
                    1. - cubic(u, 1. - y2, 1. - y1)
                } else {
                    cubic(u, y1, y2)
                }
            }
            Curve::Spring { settle_ticks } => {
                if dt >= settle_ticks {
                    return b.value;
                }
                let u = elapsed / settle_ticks as f64;
                let omega = 2. * std::f64::consts::TAU;
                let phase = omega * u;
                1. - (-8. * u).exp() * (phase.cos() + 8. / omega * phase.sin())
            }
        };
        // Extrapolate from the nearer endpoint. Avoid products of large,
        // almost equal keys with large opposing weights. For opposite signs
        // even the difference can overflow, so fall back to weighted terms.
        let delta = b.value - a.value;
        let value = if progress > 1. && delta.is_finite() {
            (progress - 1.).mul_add(delta, b.value)
        } else if progress < 0. && delta.is_finite() {
            progress.mul_add(delta, a.value)
        } else {
            (1. - progress) * a.value + progress * b.value
        };
        value.clamp(f64::MIN, f64::MAX)
    }
}

fn linear(a: f64, b: f64, elapsed: u128, total: u128) -> f64 {
    let remaining = total - elapsed;
    if a.is_sign_positive() == b.is_sign_positive() {
        // Same-sign differences cannot overflow. Interpolate from the
        // nearer endpoint so a tiny remaining weight does not round away.
        let (start, end, weight) = if elapsed <= remaining {
            (a, b, elapsed)
        } else {
            (b, a, remaining)
        };
        return (end - start).mul_add(weight as f64 / total as f64, start);
    }

    // A u64 tick distance times a u32 rate fits in 96 bits. Scale the
    // weights by an exact power of two only when products risk overflow.
    let scale = if a.abs().max(b.abs()) > f64::MAX / total as f64 / 2. {
        2.0_f64.powi(-96)
    } else {
        1.
    };
    // Retain the low integer bits and the multiplication residual so
    // opposite products can cancel before dividing by the interval.
    let product = |value: f64, weight: u128| {
        let hi = weight as f64;
        let lo = (weight as i128 - hi as i128) as f64;
        let rounded = value * (hi * scale);
        let error = value.mul_add(hi * scale, -rounded) + value * (lo * scale);
        (rounded, error)
    };
    let (left, left_error) = product(a, remaining);
    let (right, right_error) = product(b, elapsed);
    let sum = left + right;
    let right_part = sum - left;
    let sum_error = (left - (sum - right_part)) + (right - right_part);
    let result = (sum + (sum_error + (left_error + right_error))) / (total as f64 * scale);
    result.clamp(a.min(b), a.max(b))
}

fn cubic(u: f64, p: f64, q: f64) -> f64 {
    let v = 1. - u;
    3. * u * v * (v * p + u * q) + u * u * u
}

#[cfg(test)]
mod tests;
