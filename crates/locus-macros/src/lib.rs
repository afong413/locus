//! Shared macros for Locus.

mod attrs;

use proc_macro::TokenStream;

use crate::attrs::{PYO3_ONLY, is_any, strip_fn};

/// Drops an item when feature `"python"` is inactive in the downstream crate.
#[proc_macro_attribute]
pub fn python_only(_args: TokenStream, item: TokenStream) -> TokenStream {
    let item = proc_macro2::TokenStream::from(item);
    quote::quote!(#[cfg(feature = "python")] #item).into()
}

/// Makes `#[pyo3(...)]` attributes compile. Generates no code.
#[proc_macro_derive(Pyo3Inert, attributes(pyo3))]
pub fn pyo3_inert(_item: TokenStream) -> TokenStream {
    TokenStream::new()
}

/// Stand-in for `pyo3::pyclass`: returns the type unchanged, with [`Pyo3Inert`]
/// added so its `#[pyo3(...)]` attributes compile.
#[proc_macro_attribute]
pub fn pyclass(_args: TokenStream, item: TokenStream) -> TokenStream {
    let item = proc_macro2::TokenStream::from(item);
    quote::quote!(#[derive(::locus_macros::Pyo3Inert)] #item).into()
}

/// Stand-in for `pyo3::pymethods`: strips `#[new]`, `#[getter]`, `#[setter]`,
/// `#[classattr]`, `#[classmethod]`, `#[pyo3(...)]`, and `#[staticmethod]` from
/// methods and constants.
#[proc_macro_attribute]
pub fn pymethods(_args: TokenStream, item: TokenStream) -> TokenStream {
    let mut block = syn::parse_macro_input!(item as syn::ItemImpl);

    for item in &mut block.items {
        match item {
            syn::ImplItem::Fn(f) => strip_fn(&mut f.attrs, &mut f.sig),
            syn::ImplItem::Const(c) => c.attrs.retain(|a| !is_any(a, PYO3_ONLY)),
            _ => (),
        }
    }

    quote::quote!(#block).into()
}

/// Stand-in for `pyo3::pyfunction`: retains the function while removing
/// unneeded `#[pyo3(...)]` attributes, including on parameters.
#[proc_macro_attribute]
pub fn pyfunction(_args: TokenStream, item: TokenStream) -> TokenStream {
    let mut f = syn::parse_macro_input!(item as syn::ItemFn);

    strip_fn(&mut f.attrs, &mut f.sig);

    quote::quote!(#f).into()
}

/// Stand-in for `pyo3::pymodule`: deletes the module.
#[proc_macro_attribute]
pub fn pymodule(_args: TokenStream, _item: TokenStream) -> TokenStream {
    TokenStream::new()
}
