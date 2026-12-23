//! Utilities for stand-in attribute macros.

/// Attributes that are only meaningful to PyO3. Stand-in macros strip these
/// attributes.
pub(crate) const PYO3_ONLY: &[&str] = &[
    "new",
    "getter",
    "setter",
    "deleter",
    "classattr",
    "classmethod",
    "pyo3",
    "staticmethod",
];

/// Removes attributes that are only meaningful to `pyo3`.
pub(crate) fn strip_attrs(attrs: &mut Vec<syn::Attribute>) {
    attrs.retain(|a| !is_any(a, PYO3_ONLY));
}

/// Removes `pyo3` attributes from a function and its parameters.
pub(crate) fn strip_fn(attrs: &mut Vec<syn::Attribute>, sig: &mut syn::Signature) {
    strip_attrs(attrs);
    for input in &mut sig.inputs {
        if let syn::FnArg::Typed(arg) = input {
            strip_attrs(&mut arg.attrs);
        }
    }
}

pub(crate) fn is_any(attr: &syn::Attribute, names: &[&str]) -> bool {
    names.iter().any(|name| attr.path().is_ident(name))
}
