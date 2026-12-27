//! Shapes and positions in a scene.

use crate::lerp::Lerp;
use crate::py_prelude::*;

/// A position in space in a 2D scene.
#[pyclass(module = "locus._locus.geometry", frozen, eq, from_py_object)]
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Point {
    /// Horizontal position.
    #[pyo3(get)]
    pub x: f64,

    /// Vertical position.
    #[pyo3(get)]
    pub y: f64,
}

#[pymethods]
impl Point {
    #[new]
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    #[python_only]
    #[expect(clippy::unused_self, reason = "Python calls __len__ on instance")]
    fn __len__(&self) -> usize {
        2
    }

    #[python_only]
    fn __getitem__(&self, index: isize) -> PyResult<f64> {
        match index {
            0 | -2 => Ok(self.x),
            1 | -1 => Ok(self.y),
            _ => Err(PyIndexError::new_err("Point index out of range")),
        }
    }
}

impl Lerp for Point {
    fn lerp(&self, other: &Self, t: f64) -> Self {
        Self {
            x: self.x.lerp(&other.x, t),
            y: self.y.lerp(&other.y, t),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: Point = Point { x: 2.0, y: 5.0 };
    const B: Point = Point { x: 7.0, y: 4.0 };

    #[test]
    fn point_lerp_at_endpoints() {
        assert_eq!(A.lerp(&B, 0.0), A);
        assert_eq!(A.lerp(&B, 1.0), B);
    }

    #[test]
    fn point_lerp_at_midpoint() {
        let m = Point { x: 4.5, y: 4.5 };
        assert_eq!(A.lerp(&B, 0.5), m);
    }
}
