// SPDX-License-Identifier: AGPL-3.0-only
use super::{Channel, Curve::*, Error, Key};
fn key(tick: u64, value: f64, curve: super::Curve) -> Key {
    Key { tick, value, curve }
}
fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-9, "{a} vs {b}");
}

#[test]
fn gain_spring_lands_on_the_exact_declared_tick() {
    let gain = Channel::new(vec![
        key(100, 1., Spring { settle_ticks: 80 }),
        key(200, 0.5, Hold),
    ])
    .unwrap();
    assert_eq!(gain.at(99), 1.);
    assert_eq!(gain.at(100), 1.);
    close(gain.at(140), 0.5 + 0.5 * (-4.0_f64).exp());
    assert_ne!(gain.at(179), 0.5);
    for tick in [180, 181, 199, 200, 201, u64::MAX] {
        assert_eq!(gain.at(tick), 0.5);
    }
}
#[test]
fn opacity_holds_then_eases_and_repeats() {
    let c = Channel::new(vec![
        key(10, 0., Hold),
        key(30, 0.25, Linear),
        key(
            50,
            0.75,
            Bezier {
                x1: 0.,
                y1: 0.,
                x2: 0.,
                y2: 1.,
            },
        ),
        key(130, 1., Hold),
    ])
    .unwrap();
    for (t, v) in [
        (0, 0.),
        (10, 0.),
        (20, 0.),
        (29, 0.),
        (30, 0.25),
        (50, 0.75),
        (130, 1.),
        (131, 1.),
    ] {
        assert_eq!(c.at(t), v);
    }
    close(c.at(40), 0.5);
    // x(u) = u^3. At one eighth of the duration u = 1/2 and y = 1/2.
    close(c.at(60), 0.875);
    close(c.at(90), 0.75 + 0.25 * (3. * 0.5_f64.powf(2. / 3.) - 1.));
    let sample = || (0..140).map(|t| c.at(t).to_bits()).collect::<Vec<_>>();
    assert_eq!(sample(), sample());
}
#[test]
fn large_tick_origins_keep_single_tick_resolution() {
    let last = u64::MAX;
    let c = Channel::new(vec![key(last - 2, 0., Linear), key(last, 1., Hold)]).unwrap();
    assert_eq!(c.at(last - 1), 0.5);
}
#[test]
fn invalid_tracks_report_the_offending_index() {
    assert_eq!(Channel::new(vec![]).unwrap_err(), Error::Empty);
    for end in [9, 10] {
        assert_eq!(
            Channel::new(vec![key(10, 1., Hold), key(end, 0., Linear)]).unwrap_err(),
            Error::Order(1)
        );
    }
    for value in [f64::INFINITY, f64::NAN, f64::NEG_INFINITY] {
        assert_eq!(
            Channel::new(vec![key(1, value, Hold)]).unwrap_err(),
            Error::Value(0)
        );
    }
    for curve in [
        Bezier {
            x1: -0.1,
            y1: 0.,
            x2: 1.,
            y2: 0.,
        },
        Bezier {
            x1: 0.,
            y1: f64::NAN,
            x2: 1.,
            y2: 0.,
        },
        Bezier {
            x1: 0.,
            y1: 0.,
            x2: 1.1,
            y2: 0.,
        },
        Spring { settle_ticks: 0 },
        Spring { settle_ticks: 101 },
    ] {
        assert_eq!(
            Channel::new(vec![key(0, 1., curve), key(100, 0., Hold)]).unwrap_err(),
            Error::Curve(0)
        );
    }
}

#[test]
fn flat_bezier_tail_keeps_its_last_tick() {
    // x(u) = 1 - (1-u)^3, y(u) = u.
    let end = 8_000_000_000_000_000;
    let c = Channel::new(vec![
        key(
            0,
            0.,
            Bezier {
                x1: 1.,
                y1: 1. / 3.,
                x2: 1.,
                y2: 2. / 3.,
            },
        ),
        key(end, 1., Hold),
    ])
    .unwrap();
    close(c.at(end - 1), 0.999995);
}

#[test]
fn gain_follows_exact_audio_positions_between_ticks() {
    let c = Channel::new(vec![key(0, 0., Linear), key(10, 1., Hold)]).unwrap();
    // At 60,000 ticks per second sample 1 is at 1.25 ticks.
    close(c.at_sample(1, 48000, 60000).unwrap(), 0.125);
    close(c.at_sample(1, 44100, 60000).unwrap(), 6000. / 44100.);
    assert_eq!(c.at_sample(1, 0, 60000), Err(Error::Clock));
    assert_eq!(c.at_sample(1, 48000, 0), Err(Error::Clock));
    assert_eq!(c.at_sample(u64::MAX, 1, u32::MAX), Ok(1.));
}

#[test]
fn picture_and_sound_land_on_the_same_beat() {
    let c = Channel::new(vec![key(0, 1., Hold), key(120000, 0.5, Hold)]).unwrap();
    for (sample, expected) in [(95999, 1.), (96000, 0.5), (96001, 0.5)] {
        assert_eq!(c.at_sample(sample, 48000, 60000), Ok(expected));
    }
    assert_eq!(c.at(60 * 2000), c.at_sample(96000, 48000, 60000).unwrap());
    let spring = Channel::new(vec![
        key(120000, 0., Spring { settle_ticks: 100 }),
        key(120200, 1., Hold),
    ])
    .unwrap();
    assert_ne!(spring.at_sample(96079, 48000, 60000), Ok(1.));
    assert_eq!(spring.at_sample(96080, 48000, 60000), Ok(1.));
}

#[test]
fn stationary_midpoint_retains_single_ticks_and_fractional_samples() {
    // x(u) = 0.5 + 4(u - 0.5)^3, y(u) = u.
    for span in [8_000_000_000_000_000_u64, 9_000_000_000_000_000] {
        let c = Channel::new(vec![
            key(
                0,
                0.,
                Bezier {
                    x1: 1.,
                    x2: 0.,
                    y1: 1. / 3.,
                    y2: 2. / 3.,
                },
            ),
            key(span, 1., Hold),
        ])
        .unwrap();
        let mid = span / 2;
        let delta = (0.25 / span as f64).cbrt();
        close(c.at(mid - 1), 0.5 - delta);
        close(c.at(mid), 0.5);
        close(c.at(mid + 1), 0.5 + delta);
        close(
            c.at_sample(span - 1, 2, 1).unwrap(),
            0.5 - (0.125 / span as f64).cbrt(),
        );
    }
}

#[test]
fn spring_overshoots_without_infinite_values() {
    let spring = |a, b| {
        Channel::new(vec![
            key(0, a, Spring { settle_ticks: 100 }),
            key(100, b, Hold),
        ])
        .unwrap()
    };
    assert!(spring(0., 1.).at(25) > 1.);
    assert!(spring(1., 0.).at(25) < 0.);
    assert_eq!(spring(f64::MAX, f64::MAX).at(25), f64::MAX);
    assert_eq!(spring(-f64::MAX, f64::MAX).at(25), f64::MAX);
    assert_eq!(spring(f64::MAX, -f64::MAX).at(25), -f64::MAX);
    assert!(spring(-f64::MAX, f64::MAX).at(5).is_finite());
}

#[test]
fn almost_stationary_midpoints_preserve_small_control_offsets() {
    // Independently bisected x(u) = 1/2 at 75 decimal digits. With
    // y1=1/3 and y2=2/3 the expected value is the parameter itself.
    let eps = 2.0_f64.powi(-54);
    for (x1, x2, expected) in [
        (1., eps, 0.4999982670607629),
        (1. - 2. * eps, 0., 0.5000021833659674),
        (1. - 2. * eps, eps, 0.500001732935233),
    ] {
        let channel = Channel::new(vec![
            key(
                0,
                0.,
                Bezier {
                    x1,
                    x2,
                    y1: 1. / 3.,
                    y2: 2. / 3.,
                },
            ),
            key(100, 1., Hold),
        ])
        .unwrap();
        close(channel.at(50), expected);
        close(channel.at_sample(100, 2, 1).unwrap(), expected);
        assert!(channel.at(49) < expected && channel.at(51) > expected);
    }
}

#[test]
fn linear_opposing_keys_cancel_on_tick_and_sample_boundaries() {
    let a = 2.0_f64.powi(54);
    let linear =
        |end, left, right| Channel::new(vec![key(0, left, Linear), key(end, right, Hold)]).unwrap();
    let c = linear(3, a, -2. * a);
    assert_eq!(c.at(1), 0.);
    assert_eq!(c.at(2), -a);
    assert_eq!(linear(3, -2. * a, a).at(2), 0.);
    assert_eq!(linear(1, a, -2. * a).at_sample(1, 3, 1), Ok(0.));
    assert_eq!(linear(3, f64::MAX / 2., -f64::MAX).at(1), 0.);
    let extreme = linear(4, f64::MAX, -f64::MAX);
    assert_eq!(extreme.at(2), 0.);
    assert_eq!(extreme.at(1), f64::MAX / 2.);
    assert_eq!(extreme.at(3), -f64::MAX / 2.);
}

#[test]
fn linear_weights_distinguish_adjacent_ticks_on_long_spans() {
    let mid = 1_u64 << 60;
    let a = mid as f64;
    let c = Channel::new(vec![key(0, a, Linear), key(2 * mid, -a, Hold)]).unwrap();
    assert_eq!(c.at(mid - 1), 1.);
    assert_eq!(c.at(mid + 1), -1.);
    assert_eq!(c.at_sample(2 * mid - 1, 2, 1), Ok(0.5));
}
