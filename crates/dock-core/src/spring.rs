//! Critically damped spring: reaches its target as fast as possible without
//! overshooting. Uses the exact solution of the differential equation, so the
//! result does not depend on the frame rate and stays stable for long frames.

/// Angular frequency for hover magnification, in rad/s (settles in ~0.21 s).
pub const HOVER_OMEGA: f32 = 28.0;
/// Angular frequency for sliding the dock in and out when it auto-hides.
pub const SLIDE_OMEGA: f32 = 22.0;

/// Below both thresholds the spring snaps to its target and stops.
const REST_DISTANCE: f32 = 0.001;
const REST_VELOCITY: f32 = 0.01;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spring {
    pub value: f32,
    pub velocity: f32,
    pub target: f32,
    /// Angular frequency in rad/s. Settles in about `6 / omega` seconds.
    pub omega: f32,
}

impl Spring {
    /// A spring resting at `value`.
    #[must_use]
    pub const fn resting(value: f32, omega: f32) -> Self {
        Self {
            value,
            velocity: 0.0,
            target: value,
            omega,
        }
    }

    #[must_use]
    pub fn is_settled(&self) -> bool {
        self.value == self.target && self.velocity == 0.0
    }

    /// Advances the spring by `dt` seconds. Negative or zero `dt` does nothing.
    pub fn step(&mut self, dt: f32) {
        if dt <= 0.0 || self.is_settled() {
            return;
        }
        let (x, v) = self.offset_at(dt);
        if is_at_rest(x, v) {
            self.value = self.target;
            self.velocity = 0.0;
        } else {
            self.value = self.target + x;
            self.velocity = v;
        }
    }

    /// Distance from the target and velocity `t` seconds from now, without
    /// snapping to rest.
    fn offset_at(&self, t: f32) -> (f32, f32) {
        // x(t) = (x0 + c·t)·e^(−ωt), with c = v0 + ω·x0, measured from the target.
        let x0 = self.value - self.target;
        let c = self.velocity + self.omega * x0;
        let decay = (-self.omega * t).exp();
        let x = (x0 + c * t) * decay;
        let v = (c - self.omega * (x0 + c * t)) * decay;
        (x, v)
    }

    /// The whole motion from now until rest, as cubic segments a compositor
    /// can play on its own thread. The UI thread hands it over once and then
    /// does nothing until the motion ends, instead of stepping every frame.
    ///
    /// Each segment spans `segment_seconds` (the last one may end early,
    /// where the spring comes to rest). Segments match the spring's value and
    /// velocity at both ends, so the motion has no jumps or kinks. A settled
    /// spring, a non-positive `segment_seconds` or a non-positive `omega`
    /// gives an empty curve.
    #[must_use]
    pub fn curve(&self, segment_seconds: f32) -> Curve {
        let mut curve = Curve {
            segments: Vec::new(),
            duration: 0.0,
            target: self.target,
        };
        if self.is_settled()
            || segment_seconds.is_nan()
            || segment_seconds <= 0.0
            || self.omega.is_nan()
            || self.omega <= 0.0
        {
            return curve;
        }
        let (mut x0, mut v0) = (self.value - self.target, self.velocity);
        for i in 1..=MAX_CURVE_SEGMENTS {
            let begin = (i - 1) as f32 * segment_seconds;
            let (mut x1, mut v1) = self.offset_at(i as f32 * segment_seconds);
            let resting = is_at_rest(x1, v1) || i == MAX_CURVE_SEGMENTS;
            if resting {
                (x1, v1) = (0.0, 0.0);
            }
            curve.segments.push(CubicSegment::hermite(
                begin,
                segment_seconds,
                (self.target + x0, v0),
                (self.target + x1, v1),
            ));
            if resting {
                curve.duration = i as f32 * segment_seconds;
                break;
            }
            (x0, v0) = (x1, v1);
        }
        curve
    }
}

/// True when the spring is close enough to snap to its target and stop.
fn is_at_rest(offset: f32, velocity: f32) -> bool {
    offset.abs() < REST_DISTANCE && velocity.abs() < REST_VELOCITY
}

/// Upper bound on segments in one curve, so a bad input cannot loop forever.
const MAX_CURVE_SEGMENTS: usize = 1024;

/// One piece of a [`Curve`]:
/// `value(s) = constant + linear·s + quadratic·s² + cubic·s³`,
/// where `s` is seconds since `begin`. This is the form a DirectComposition
/// animation takes for each segment (`AddCubic`); for keyframe APIs, sample
/// it with [`CubicSegment::value`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CubicSegment {
    /// Seconds from the start of the curve.
    pub begin: f32,
    pub constant: f32,
    pub linear: f32,
    pub quadratic: f32,
    pub cubic: f32,
}

impl CubicSegment {
    /// The cubic over `span` seconds that starts at `start` and ends at
    /// `end`, each given as (value, velocity).
    #[must_use]
    pub fn hermite(begin: f32, span: f32, start: (f32, f32), end: (f32, f32)) -> Self {
        let (p0, v0) = start;
        let (p1, v1) = end;
        let slope = (p1 - p0) / span;
        Self {
            begin,
            constant: p0,
            linear: v0,
            quadratic: (3.0 * slope - 2.0 * v0 - v1) / span,
            cubic: (v0 + v1 - 2.0 * slope) / (span * span),
        }
    }

    /// Value `s` seconds after `begin`.
    #[must_use]
    pub fn value(&self, s: f32) -> f32 {
        self.constant + s * (self.linear + s * (self.quadratic + s * self.cubic))
    }
}

/// A spring's motion until rest, ready for the compositor.
/// See [`Spring::curve`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Curve {
    pub segments: Vec<CubicSegment>,
    /// Seconds until the last segment ends at `target`.
    pub duration: f32,
    /// Where the motion ends and stays.
    pub target: f32,
}

impl Curve {
    /// Value `t` seconds from the start. Before the start it is the first
    /// value; after the end, or for an empty curve, it is `target`.
    #[must_use]
    pub fn value_at(&self, t: f32) -> f32 {
        if t >= self.duration {
            return self.target;
        }
        let t = t.max(0.0);
        self.segments
            .iter()
            .rev()
            .find(|segment| segment.begin <= t)
            .map_or(self.target, |segment| segment.value(t - segment.begin))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn toward_one() -> Spring {
        Spring {
            target: 1.0,
            ..Spring::resting(0.0, HOVER_OMEGA)
        }
    }

    fn run(mut spring: Spring, seconds: f32, dt: f32) -> Spring {
        let steps = (seconds / dt).round() as usize;
        for _ in 0..steps {
            spring.step(dt);
        }
        spring
    }

    #[test]
    fn settles_on_target_within_a_second() {
        assert!(run(toward_one(), 1.0, 1.0 / 60.0).is_settled());
    }

    #[test]
    fn never_overshoots() {
        let mut spring = toward_one();
        for _ in 0..240 {
            spring.step(1.0 / 240.0);
            assert!(spring.value <= 1.0, "overshot to {}", spring.value);
        }
    }

    #[test]
    fn same_result_at_60_and_144_hz() {
        let a = run(toward_one(), 0.1, 1.0 / 60.0);
        let b = run(toward_one(), 0.1, 1.0 / 144.0);
        assert!(
            (a.value - b.value).abs() < 0.02,
            "{} vs {}",
            a.value,
            b.value
        );
    }

    #[test]
    fn a_single_long_frame_stays_stable() {
        let spring = run(toward_one(), 2.0, 2.0);
        assert!(spring.is_settled());
    }

    #[test]
    fn zero_or_negative_time_does_nothing() {
        let mut spring = toward_one();
        spring.step(0.0);
        spring.step(-1.0);
        assert_eq!(spring, toward_one());
    }

    #[test]
    fn curve_follows_the_spring() {
        let spring = toward_one();
        let curve = spring.curve(1.0 / 60.0);
        for i in 0..=60 {
            let t = i as f32 / 120.0;
            let exact = run(spring, t, t.max(1e-6)).value;
            let played = curve.value_at(t);
            assert!(
                (exact - played).abs() < 0.005,
                "t={t}: spring {exact}, curve {played}"
            );
        }
    }

    #[test]
    fn curve_segments_join_without_jumps() {
        let curve = toward_one().curve(0.02);
        for pair in curve.segments.windows(2) {
            let [a, b] = pair else { continue };
            let end_of_a = a.value(b.begin - a.begin);
            assert!(
                (end_of_a - b.constant).abs() < 1e-4,
                "{end_of_a} vs {}",
                b.constant
            );
        }
    }

    #[test]
    fn curve_ends_at_the_target_and_stays() {
        let curve = toward_one().curve(1.0 / 60.0);
        assert!(
            curve.duration > 0.1 && curve.duration < 1.0,
            "{}",
            curve.duration
        );
        assert_eq!(curve.value_at(curve.duration), 1.0);
        assert_eq!(curve.value_at(10.0), 1.0);
        let Some(last) = curve.segments.last() else {
            panic!("a moving spring gave an empty curve");
        };
        let end = last.value(curve.duration - last.begin);
        assert!((end - 1.0).abs() < 1e-4, "{end}");
    }

    #[test]
    fn settled_spring_or_bad_input_gives_an_empty_curve() {
        let settled = Spring::resting(1.0, HOVER_OMEGA);
        assert!(settled.curve(0.02).segments.is_empty());
        assert!(toward_one().curve(0.0).segments.is_empty());
        assert!(toward_one().curve(f32::NAN).segments.is_empty());
        let frozen = Spring {
            omega: 0.0,
            ..toward_one()
        };
        assert!(frozen.curve(0.02).segments.is_empty());
        assert_eq!(frozen.curve(0.02).value_at(0.5), 1.0);
    }

    #[test]
    fn hermite_matches_both_ends() {
        let segment = CubicSegment::hermite(0.0, 0.5, (2.0, -1.0), (5.0, 3.0));
        assert!((segment.value(0.0) - 2.0).abs() < 1e-6);
        assert!((segment.value(0.5) - 5.0).abs() < 1e-5);
        // Exact derivative of the cubic, not a finite difference: the
        // quadratic term makes a difference quotient miss by about q·h.
        let slope = |s: f32| {
            segment.linear + 2.0 * segment.quadratic * s + 3.0 * segment.cubic * s * s
        };
        assert!((slope(0.0) + 1.0).abs() < 1e-5, "{}", slope(0.0));
        assert!((slope(0.5) - 3.0).abs() < 1e-4, "{}", slope(0.5));
    }
}
