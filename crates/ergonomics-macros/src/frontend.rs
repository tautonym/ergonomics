//! Shared derive dispatch and function, constructor, and method builder routing.

use proc_macro2::TokenStream;

mod configured;

pub(crate) fn expand_derive(
    input: proc_macro::TokenStream,
    expand: fn(syn::DeriveInput) -> syn::Result<TokenStream>,
) -> proc_macro::TokenStream {
    syn::parse(input)
        .map(configured::prepare)
        .and_then(expand)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}

pub(crate) fn expand_builder(args: TokenStream, input: TokenStream) -> syn::Result<TokenStream> {
    match syn::parse2::<syn::Item>(input.clone())? {
        syn::Item::Fn(_) => crate::function::expand(args, input),
        syn::Item::Impl(implementation)
            if crate::method_builder::has_selection(&implementation) =>
        {
            crate::method_builder::expand(args, implementation)
        }
        syn::Item::Impl(_) => crate::constructor::expand(args, input),
        _ => Err(syn::Error::new_spanned(
            input,
            "#[ergonomics::builder] expects a free function or an inherent impl",
        )),
    }
}
