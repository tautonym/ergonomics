use super::*;

fn expansion(source: &str) -> syn::Result<TokenStream> {
    expand(syn::parse_str(source)?)
}

fn finalizer<'a>(file: &'a syn::File, name: &str) -> (&'a syn::ItemImpl, &'a syn::ImplItemFn) {
    file.items
        .iter()
        .find_map(|item| match item {
            syn::Item::Impl(implementation) if implementation.trait_.is_none() => {
                implementation.items.iter().find_map(|item| match item {
                    syn::ImplItem::Fn(method) if method.sig.ident == name => {
                        Some((implementation, method))
                    }
                    _ => None,
                })
            }
            _ => None,
        })
        .expect("generated completion method")
}

#[path = "builder_tests/inputs.rs"]
mod inputs;

#[path = "builder_tests/completion.rs"]
mod completion;

#[path = "builder_tests/opaque_outputs.rs"]
mod opaque_outputs;

#[path = "builder_tests/sized_predicates.rs"]
mod sized_predicates;
