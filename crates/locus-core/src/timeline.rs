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

/// A value that moves from `from` to `to` over `duration` seconds.
#[pyclass(frozen, eq, from_py_object)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tween {
    /// Initial value.
    #[pyo3(get, name = "from_")]
    pub from: f64,

    /// Final value.
    #[pyo3(get)]
    pub to: f64,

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
    #[pyo3(signature = (from_, to, /, *, duration = 1.0, easing = Easing::Linear))]
    #[must_use]
    pub fn new(from_: f64, to: f64, duration: f64, easing: Easing) -> Self {
        Self {
            from: from_,
            to,
            duration,
            easing,
        }
    }

    /// The tween's value after `t` seconds.
    #[must_use]
    pub fn value_at(&self, t: f64) -> f64 {
        let progress = if self.duration > 0.0 {
            (t / self.duration).clamp(0.0, 1.0)
        } else {
            f64::from(t >= 0.0)
        };
        self.from + (self.to - self.from) * self.easing.apply(progress)
    }
}

/// A tween placed on a timeline.
#[derive(Debug, Clone, Copy)]
struct Placed {
    /// Start time, in seconds.
    start: f64,

    /// Placed tween.
    tween: Tween,
}

impl Placed {
    /// The placed tween's value at time `t` seconds.
    fn value_at(&self, t: f64) -> f64 {
        self.tween.value_at(t - self.start)
    }
}

/// Tweens laid out in time.
#[pyclass]
#[derive(Debug, Clone, Default)]
pub struct Timeline {
    placed: Vec<Placed>,
}

#[pymethods]
impl Timeline {
    /// An empty timeline.
    #[new]
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Add `tween` to the timeline starting at time `start`.
    pub fn add_at(&mut self, start: f64, tween: Tween) {
        self.placed.push(Placed { start, tween });
    }

    /// Add `tween` to the end of the timeline.
    pub fn then(&mut self, tween: Tween) {
        self.add_at(self.end(), tween);
    }

    /// When the last tween finishes, in seconds.
    #[must_use]
    pub fn end(&self) -> f64 {
        self.placed
            .iter()
            .map(|p| p.start + p.tween.duration)
            .fold(0.0, f64::max)
    }

    /// The value of every tween at time `t`, in the order they were added.
    #[must_use]
    pub fn values_at(&self, t: f64) -> Vec<f64> {
        self.placed.iter().map(|p| p.value_at(t)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TWEEN: Tween = Tween {
        from: 10.0,
        to: 20.0,
        duration: 2.0,
        easing: Easing::Linear,
    };

    #[test]
    fn starts_at_from() {
        assert_eq!(TWEEN.value_at(0.0), 10.0);
    }

    #[test]
    fn halfway_at_midpoint() {
        assert_eq!(TWEEN.value_at(1.0), 15.0);
    }

    #[test]
    fn ends_at_to() {
        assert_eq!(TWEEN.value_at(2.0), 20.0);
    }

    #[test]
    fn clamped_outside_range() {
        assert_eq!(TWEEN.value_at(-1.0), 10.0);
        assert_eq!(TWEEN.value_at(3.0), 20.0);
    }

    #[test]
    fn duration_zero() {
        let jump = Tween {
            duration: 0.0,
            ..TWEEN
        };
        assert_eq!(jump.value_at(-1.0), 10.0);
        assert_eq!(jump.value_at(0.0), 20.0);
        assert_eq!(jump.value_at(1.0), 20.0);
    }

    #[test]
    fn ease_in_less_than_halfway_at_midpoint() {
        let ease_in = Tween {
            easing: Easing::In,
            ..TWEEN
        };
        assert!(ease_in.value_at(1.0) < 15.0);
    }

    #[test]
    fn ease_out_more_than_halfway_at_midpoint() {
        let ease_out = Tween {
            easing: Easing::Out,
            ..TWEEN
        };
        assert!(ease_out.value_at(1.0) > 15.0);
    }

    #[test]
    fn ease_in_out_halfway_at_midpoint() {
        let ease_in_out = Tween {
            easing: Easing::InOut,
            ..TWEEN
        };
        assert_eq!(ease_in_out.value_at(1.0), 15.0);
    }

    #[test]
    fn default_timeline() {
        let tl = Timeline::new();
        assert_eq!(tl.values_at(0.0), Vec::<f64>::new());
        assert_eq!(tl.end(), 0.0);
    }

    #[test]
    fn add_to_timeline() {
        let mut tl = Timeline::new();
        tl.add_at(1.0, TWEEN);
        tl.add_at(2.0, TWEEN);
        assert_eq!(tl.values_at(3.0), [20.0, 15.0]);
        assert_eq!(tl.end(), 4.0);
    }

    #[test]
    fn then_appends_to_timeline() {
        let mut tl = Timeline::new();
        tl.then(TWEEN);
        tl.then(TWEEN);
        assert_eq!(tl.values_at(0.0), [10.0, 10.0]);
        assert_eq!(tl.values_at(2.0), [20.0, 10.0]);
        assert_eq!(tl.values_at(4.0), [20.0, 20.0]);
        assert_eq!(tl.end(), 4.0);
    }
}
