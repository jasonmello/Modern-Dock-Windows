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
        // x(t) = (x0 + c·t)·e^(−ωt), with c = v0 + ω·x0, measured from the target.
        let x0 = self.value - self.target;
        let c = self.velocity + self.omega * x0;
        let decay = (-self.omega * dt).exp();
        let x = (x0 + c * dt) * decay;
        let v = (c - self.omega * (x0 + c * dt)) * decay;

        if x.abs() < REST_DISTANCE && v.abs() < REST_VELOCITY {
            self.value = self.target;
            self.velocity = 0.0;
        } else {
            self.value = self.target + x;
            self.velocity = v;
        }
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
}
