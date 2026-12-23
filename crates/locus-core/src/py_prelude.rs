//! pyo3's prelude with the `python` feature, and do-nothing stand-ins for its
//! attribute macros from `locus-macros` without it.

#![allow(unused_imports, reason = "not every item is used in every build")]

#[cfg(not(feature = "python"))]
pub(crate) use locus_macros::{pyclass, pyfunction, pymethods, pymodule};

#[cfg(feature = "python")]
pub(crate) use pyo3::{exceptions::PyValueError, prelude::*};

pub(crate) use locus_macros::python_only;
