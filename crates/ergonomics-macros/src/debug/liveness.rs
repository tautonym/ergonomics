use super::{FieldOptions, FieldPolicy, Names};
use proc_macro2::TokenStream;
use quote::quote;
use syn::{DeriveInput, Field, Generics};

pub(super) fn expand(
    input: &DeriveInput,
    generics: &Generics,
    fields: &[&Field],
    policies: &[FieldOptions],
    names: &mut Names,
) -> TokenStream {
    let callbacks = fields
        .iter()
        .zip(policies)
        .filter_map(|(field, options)| {
            let FieldPolicy::Summary(path) = &options.policy else {
                return None;
            };
            let ty = &field.ty;
            let value = names.fresh("__ergonomics_debug_value");
            let body = if let Some(members) = &options.flatten {
                let view = names.fresh("__ergonomics_debug_view");
                quote! {
                    let #view = #path(#value);
                    let _ = (#(&#view.#members,)*);
                }
            } else {
                // Tuple discard also accepts unit and must-use return values.
                quote!(let _ = (#path(#value),);)
            };
            // A typed, uncalled closure preserves callback coercions and does
            // not read any owner field or let a borrowed result escape.
            Some(quote!(let _ = |#value: &#ty| { #body };))
        })
        .collect::<Vec<_>>();
    if callbacks.is_empty() {
        return TokenStream::new();
    }
    let witness = names.fresh("__ErgonomicsDebugCallbacks");
    let method = names.fresh("__ergonomics_debug_callbacks");
    let root = names.fresh("__ErgonomicsDebugCallbackRoot");
    let constant = names.fresh("__ERGONOMICS_DEBUG_CALLBACKS");
    let name = &input.ident;
    let (impl_generics, type_generics, where_clause) = generics.split_for_impl();
    // Derived Debug reads intentionally do not make fields live. A separate,
    // unnameable witness makes only selected callbacks and view members live.
    // The const root covers the MSRV's traversal; the dyn root covers newer
    // compilers. Neither invokes the witness or adds a bound to the owner.
    quote! {
        const _: () = {
            trait #witness {
                fn #method(&self);
            }
            impl #impl_generics #witness for #name #type_generics #where_clause {
                fn #method(&self) {
                    #(#callbacks)*
                }
            }
            pub(crate) trait #root {
                const #constant: ();
            }
            impl #impl_generics #root for #name #type_generics #where_clause {
                const #constant: () = {
                    let _ = <Self as #witness>::#method;
                };
            }
            let _ = <dyn #witness>::#method;
        };
    }
}
