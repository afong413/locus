//! Linear interpolation between values.

/// A value that can be blended with another of its type.
pub trait Lerp {
    /// Interpolate from `self` to `other`. `t = 0` gives `self`, `t = 1` gives
    /// `other`.
    #[must_use]
    fn lerp(&self, other: &Self, t: f64) -> Self;
}

impl Lerp for f64 {
    fn lerp(&self, other: &Self, t: f64) -> Self {
        self * (1.0 - t) + other * t
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn f64_lerp_at_endpoints() {
        assert_eq!(10.0_f64.lerp(&20.0, 0.0), 10.0);
        assert_eq!(10.0_f64.lerp(&20.0, 1.0), 20.0);
    }

    #[test]
    fn f64_lerp_at_midpoint() {
        assert_eq!(10.0_f64.lerp(&20.0, 0.5), 15.0);
    }

    #[test]
    fn large_values() {
        assert_eq!(1e16.lerp(&1.0, 1.0), 1.0);
        assert_eq!(1e16.lerp(&2e16, 0.5), 1.5e16);
        assert_eq!(1.0_f64.lerp(&1e16, 1.0), 1e16);
    }
}
