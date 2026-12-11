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
        let i = self.0.partition_point(|k| k.tick <= tick);
        if i == 0 {
            return self.0[0].value;
        }
        let a = self.0[i - 1];
        if tick == a.tick || i == self.0.len() {
            return a.value;
        }
        let b = self.0[i];
        let dt = tick - a.tick;
        let t = dt as f64 / (b.tick - a.tick) as f64;
        let progress = match a.curve {
            Curve::Hold => return a.value,
            Curve::Linear => t,
            Curve::Bezier { x1, y1, x2, y2 } => {
                // Invert x before sampling y. Fixed bisection also works
                // where a Newton step would encounter a zero derivative.
                let (mut lo, mut hi) = (0., 1.);
                for _ in 0..60 {
                    let u = (lo + hi) * 0.5;
                    let x = cubic(u, x1, x2);
                    if x == t {
                        lo = u;
                        hi = u;
                        break;
                    }
                    if x < t {
                        lo = u
                    } else {
                        hi = u
                    }
                }
                cubic((lo + hi) * 0.5, y1, y2)
            }
            Curve::Spring { settle_ticks } => {
                if dt >= settle_ticks {
                    return b.value;
                }
                let u = dt as f64 / settle_ticks as f64;
                let omega = 2. * std::f64::consts::TAU;
                let phase = omega * u;
                1. - (-8. * u).exp() * (phase.cos() + 8. / omega * phase.sin())
            }
        };
        (1. - progress) * a.value + progress * b.value
    }
}

fn cubic(u: f64, p: f64, q: f64) -> f64 {
    let v = 1. - u;
    3. * u * v * (v * p + u * q) + u * u * u
}

#[cfg(test)]
mod tests;
