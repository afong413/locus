#![allow(
    clippy::needless_pass_by_value,
    reason = "PyO3 can only extract owned arguments"
)]

use pyo3::prelude::*;

#[pymodule]
mod _locus {
    use super::pyfunction;

    /// Return the version of the compiled Locus core.
    #[pyfunction]
    fn version() -> &'static str {
        env!("CARGO_PKG_VERSION")
    }

    /// Run the Locus command-line interface.
    #[pyfunction]
    fn cli(argv: Vec<String>) -> i32 {
        locus_cli::run(&argv)
    }

    #[pymodule_export]
    use locus_core::timeline::{Easing, Timeline, Tween};
}
