//! Values that change over time.

use crate::py_prelude::*;

/// How a tween's progress speeds up and slows down.
#[pyclass(frozen, eq, eq_int, from_py_object)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Easing {
    /// Constant speed.
    Linear,
    /// Starts slow, ends fast.
    In,
    /// Starts fast, ends slow.
    Out,
    /// Slow at both ends.
    InOut,
}

impl Easing {
    /// Reshape `p`, a progress from 0 to 1.
    pub fn apply(self, p: f64) -> f64 {
        match self {
            Self::Linear => p,
            Self::In => p * p,
            Self::Out => 1.0 - (1.0 - p) * (1.0 - p),
            Self::InOut => p * p * (3.0 - 2.0 * p),
        }
    }
}

/// A value that moves from `from` to `to` over `duration` seconds, starting
/// at time `start`.
#[pyclass(frozen, eq)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tween {
    /// Initial value.
    #[pyo3(get, name = "from_")]
    pub from: f64,

    /// Final value.
    #[pyo3(get)]
    pub to: f64,

    /// Starting time, in seconds.
    #[pyo3(get)]
    pub start: f64,

    /// Duration, in seconds.
    #[pyo3(get)]
    pub duration: f64,

    /// Easing method.
    #[pyo3(get)]
    pub easing: Easing,
}

#[pymethods]
impl Tween {
    #[new]
    #[must_use]
    pub fn new(from_: f64, to: f64, start: f64, duration: f64, easing: Easing) -> Self {
        Self {
            from: from_,
            to,
            start,
            duration,
            easing,
        }
    }

    /// The tween's value at time `t` seconds.
    #[must_use]
    pub fn value_at(&self, t: f64) -> f64 {
        let progress = if self.duration > 0.0 {
            ((t - self.start) / self.duration).clamp(0.0, 1.0)
        } else {
            f64::from(t >= self.start)
        };
        self.from + (self.to - self.from) * self.easing.apply(progress)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TWEEN: Tween = Tween {
        from: 10.0,
        to: 20.0,
        start: 1.0,
        duration: 2.0,
        easing: Easing::Linear,
    };

    #[test]
    fn starts_at_from() {
        assert_eq!(TWEEN.value_at(1.0), 10.0);
    }

    #[test]
    fn halfway_at_midpoint() {
        assert_eq!(TWEEN.value_at(2.0), 15.0);
    }

    #[test]
    fn ends_at_to() {
        assert_eq!(TWEEN.value_at(3.0), 20.0);
    }

    #[test]
    fn clamped_outside_range() {
        assert_eq!(TWEEN.value_at(0.0), 10.0);
        assert_eq!(TWEEN.value_at(4.0), 20.0);
    }

    #[test]
    fn duration_zero() {
        let jump = Tween {
            duration: 0.0,
            ..TWEEN
        };
        assert_eq!(jump.value_at(0.0), 10.0);
        assert_eq!(jump.value_at(1.0), 20.0);
        assert_eq!(jump.value_at(2.0), 20.0);
    }

    #[test]
    fn ease_in_less_than_halfway_at_midpoint() {
        let ease_in = Tween {
            easing: Easing::In,
            ..TWEEN
        };
        assert!(ease_in.value_at(2.0) < 15.0);
    }

    #[test]
    fn ease_out_more_than_halfway_at_midpoint() {
        let ease_out = Tween {
            easing: Easing::Out,
            ..TWEEN
        };
        assert!(ease_out.value_at(2.0) > 15.0);
    }

    #[test]
    fn ease_in_out_halfway_at_midpoint() {
        let ease_in_out = Tween {
            easing: Easing::InOut,
            ..TWEEN
        };
        assert_eq!(ease_in_out.value_at(2.0), 15.0);
    }
}
