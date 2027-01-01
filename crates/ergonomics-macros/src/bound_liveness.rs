//! Keep authored predicates visible to dead-code analysis without changing
//! the classification or behavior of the generated standard trait impl.

use proc_macro2::TokenStream;
use quote::quote;
use syn::{Generics, Ident};

pub(crate) fn expand(owner: &Ident, generics: &Generics, proof_name: Ident) -> TokenStream {
    let (impl_generics, type_generics, where_clause) = generics.split_for_impl();
    quote! {
        const _: () = {
            // This private, unnameable marker intentionally has no runtime
            // use. Making only the marker a dead-code root lets Rust observe
            // the authored predicates on its impl. The allowance does not
            // cover the owner, its fields, or the standard trait impl.
            // Rooting the impl also marks the owner used; unread fields and
            // unconstructed variants retain their normal diagnostics.
            #[allow(dead_code)]
            trait #proof_name {}

            impl #impl_generics #proof_name for #owner #type_generics #where_clause {}
        };
    }
}

#[cfg(test)]
#[path = "bound_liveness_tests.rs"]
mod tests;
