#![allow(
    clippy::needless_pass_by_value,
    reason = "PyO3 can only extract owned arguments"
)]

use pyo3::prelude::*;

/// Recursively add submodules and point every item at its import path.
fn register_submodules(
    module: &Bound<'_, PyModule>,
    sys_modules: &Bound<'_, PyAny>,
) -> PyResult<()> {
    for (_, value) in module.dict() {
        let Ok(submodule) = value.cast::<PyModule>() else {
            continue;
        };

        let name: String = submodule.name()?.extract()?;
        if !name.starts_with("_locus.") {
            continue;
        }
        let path = format!("locus.{name}");
        submodule.setattr("__name__", &path)?;
        sys_modules.set_item(&path, submodule)?;
        register_submodules(submodule, sys_modules)?;
    }
    Ok(())
}

#[pymodule]
mod _locus {
    use crate::register_submodules;
    use pyo3::prelude::*;

    #[pymodule]
    mod timeline {
        #[pymodule_export]
        use locus_core::timeline::{Easing, PyTween, Timeline};
    }

    #[pymodule]
    mod geometry {
        #[pymodule_export]
        use locus_core::geometry::Point;
    }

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

    /// Register submodules so `from locus._locus.timeline import ...` works.
    #[pymodule_init]
    fn init(py: Python<'_>) -> PyResult<()> {
        let sys_modules = py.import("sys")?.getattr("modules")?;
        let m = sys_modules.get_item("locus._locus")?;
        register_submodules(m.cast()?, &sys_modules)
    }
}
