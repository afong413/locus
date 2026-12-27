//! Values that change over time.

use crate::{geometry::Point, lerp::Lerp, py_prelude::*};

/// How a tween's progress speeds up and slows down.
#[pyclass(module = "locus._locus.timeline", frozen, eq, eq_int, from_py_object)]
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
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tween<T> {
    /// Initial value.
    pub from: T,

    /// Final value.
    pub to: T,

    /// Duration, in seconds.
    pub duration: f64,

    /// Easing method.
    pub easing: Easing,
}

impl<T> Tween<T> {
    #[must_use]
    pub fn new(from: T, to: T, duration: f64, easing: Easing) -> Self {
        Self {
            from,
            to,
            duration,
            easing,
        }
    }
}

impl<T: Lerp> Tween<T> {
    /// The tween's value after `t` seconds.
    #[must_use]
    pub fn value_at(&self, t: f64) -> T {
        let progress = if self.duration > 0.0 {
            (t / self.duration).clamp(0.0, 1.0)
        } else {
            f64::from(t >= 0.0)
        };
        self.from.lerp(&self.to, self.easing.apply(progress))
    }
}

/// Values that can be animated.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "python", derive(FromPyObject, IntoPyObject))]
pub enum Value {
    /// Number value, represented by [`f64`].
    Number(f64),

    /// Point value, represented by [`Point`].
    Point(Point),
}

/// A tween whose values match [`Value`]'s cases.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AnyTween {
    /// A tween between numbers.
    Number(Tween<f64>),

    /// A tween between points.
    Point(Tween<Point>),
}

#[cfg(feature = "python")]
impl<'a, 'py> FromPyObject<'a, 'py> for AnyTween {
    type Error = PyErr;

    const INPUT_TYPE: pyo3::inspect::PyStaticExpr =
        <PyTween as pyo3::type_object::PyTypeCheck>::TYPE_HINT;

    fn extract(obj: Borrowed<'a, 'py, PyAny>) -> PyResult<Self> {
        Ok(obj.cast::<PyTween>()?.get().0)
    }
}

impl From<Tween<f64>> for AnyTween {
    fn from(value: Tween<f64>) -> Self {
        Self::Number(value)
    }
}

impl From<Tween<Point>> for AnyTween {
    fn from(value: Tween<Point>) -> Self {
        Self::Point(value)
    }
}

/// Evaluate `$body` with `$t` bound to whichever tween `$any` holds.
macro_rules! with_tween {
    ($any:expr, $t:ident => $body:expr) => {
        match $any {
            AnyTween::Number($t) => $body,
            AnyTween::Point($t) => $body,
        }
    };
}

/// Evaluate `$body` with `$t` bound to whichever tween `$any` holds, and wrap
/// with [`Value`].
macro_rules! map_tween {
    ($any:expr, $t:ident => $body:expr) => {
        match $any {
            AnyTween::Number($t) => Value::Number($body),
            AnyTween::Point($t) => Value::Point($body),
        }
    };
}

#[python_only]
#[pyclass(
    name = "Tween",
    module = "locus._locus.timeline",
    generic,
    frozen,
    eq,
    from_py_object
)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PyTween(AnyTween);

#[python_only]
#[pymethods]
impl PyTween {
    #[new]
    #[pyo3(signature = (from_, to, /, *, duration = 1.0, easing = Easing::Linear))]
    fn new(from_: Value, to: Value, duration: f64, easing: Easing) -> PyResult<Self> {
        let tween = match (from_, to) {
            (Value::Number(a), Value::Number(b)) => Tween::new(a, b, duration, easing).into(),
            (Value::Point(a), Value::Point(b)) => Tween::new(a, b, duration, easing).into(),
            _ => return Err(PyTypeError::new_err("from_ and to must be the same type")),
        };
        Ok(Self(tween))
    }

    #[getter]
    fn from_(&self) -> Value {
        map_tween!(self.0, t => t.from)
    }

    #[getter]
    fn to(&self) -> Value {
        map_tween!(self.0, t => t.to)
    }

    #[getter]
    fn duration(&self) -> f64 {
        with_tween!(self.0, t => t.duration)
    }

    #[getter]
    fn easing(&self) -> Easing {
        with_tween!(self.0, t => t.easing)
    }

    fn value_at(&self, t: f64) -> Value {
        map_tween!(self.0, tween => tween.value_at(t))
    }
}

/// A tween placed on a timeline.
#[derive(Debug, Clone, Copy)]
struct Placed {
    /// Start time, in seconds.
    start: f64,

    /// Placed tween.
    tween: AnyTween,
}

impl Placed {
    /// The placed tween's value at time `t` seconds.
    fn value_at(&self, t: f64) -> Value {
        map_tween!(self.tween, tween => tween.value_at(t - self.start))
    }
}

/// Tweens laid out in time.
#[pyclass(module = "locus._locus.timeline")]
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
    pub fn add_at(&mut self, start: f64, tween: AnyTween) {
        self.placed.push(Placed { start, tween });
    }

    /// Add `tween` to the end of the timeline.
    pub fn then(&mut self, tween: AnyTween) {
        self.add_at(self.end(), tween);
    }

    /// When the last tween finishes, in seconds.
    #[must_use]
    pub fn end(&self) -> f64 {
        self.placed
            .iter()
            .map(|p| p.start + with_tween!(p.tween, t => t.duration))
            .fold(0.0, f64::max)
    }

    /// The value of every tween at time `t`, in the order they were added.
    #[must_use]
    pub fn values_at(&self, t: f64) -> Vec<Value> {
        self.placed.iter().map(|p| p.value_at(t)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TWEEN: Tween<f64> = Tween {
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
        assert_eq!(tl.values_at(0.0), Vec::<Value>::new());
        assert_eq!(tl.end(), 0.0);
    }

    #[test]
    fn add_to_timeline() {
        let mut tl = Timeline::new();
        tl.add_at(1.0, TWEEN.into());
        tl.add_at(2.0, TWEEN.into());
        assert_eq!(
            tl.values_at(3.0),
            [Value::Number(20.0), Value::Number(15.0)]
        );
        assert_eq!(tl.end(), 4.0);
    }

    #[test]
    fn then_appends_to_timeline() {
        let mut tl = Timeline::new();
        tl.then(TWEEN.into());
        tl.then(TWEEN.into());
        assert_eq!(
            tl.values_at(0.0),
            [Value::Number(10.0), Value::Number(10.0)]
        );
        assert_eq!(
            tl.values_at(2.0),
            [Value::Number(20.0), Value::Number(10.0)]
        );
        assert_eq!(
            tl.values_at(4.0),
            [Value::Number(20.0), Value::Number(20.0)]
        );
        assert_eq!(tl.end(), 4.0);
    }

    #[test]
    fn number_and_point_tweens() {
        let a = Point { x: 2.0, y: 5.0 };
        let b = Point { x: 7.0, y: 4.0 };
        let m = Point { x: 4.5, y: 4.5 };

        let mut tl = Timeline::new();
        tl.then(TWEEN.into());
        tl.add_at(0.0, Tween::new(a, b, 2.0, Easing::Linear).into());

        assert_eq!(tl.values_at(0.0), [Value::Number(10.0), Value::Point(a)]);
        assert_eq!(tl.values_at(1.0), [Value::Number(15.0), Value::Point(m)]);
        assert_eq!(tl.values_at(2.0), [Value::Number(20.0), Value::Point(b)]);
    }
}
