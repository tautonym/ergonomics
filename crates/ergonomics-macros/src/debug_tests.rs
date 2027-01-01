use super::*;

fn expansion(source: &str) -> syn::ItemImpl {
    let file: syn::File = syn::parse2(expand(syn::parse_str(source).unwrap()).unwrap()).unwrap();
    file.items
        .into_iter()
        .find_map(|item| match item {
            syn::Item::Impl(implementation) => Some(implementation),
            _ => None,
        })
        .expect("Debug implementation")
}

fn error(source: &str) -> String {
    expand(syn::parse_str(source).unwrap())
        .unwrap_err()
        .to_string()
}

fn body(implementation: &syn::ItemImpl) -> String {
    let [syn::ImplItem::Fn(method)] = implementation.items.as_slice() else {
        panic!("one Debug formatting method");
    };
    method.block.to_token_stream().to_string()
}

fn predicates(implementation: &syn::ItemImpl) -> Vec<String> {
    implementation
        .generics
        .where_clause
        .iter()
        .flat_map(|clause| &clause.predicates)
        .map(|predicate| quote!(#predicate).to_string())
        .collect()
}

#[path = "debug_tests/options.rs"]
mod options;

#[path = "debug_tests/bounds.rs"]
mod bounds;

#[path = "debug_tests/emission.rs"]
mod emission;

#[path = "debug_tests/omission.rs"]
mod omission;

#[path = "debug_tests/summary_emission.rs"]
mod summary_emission;

#[path = "debug_tests/summary_options.rs"]
mod summary_options;

#[path = "debug_tests/formatting_options.rs"]
mod formatting_options;

#[path = "debug_tests/formatting_emission.rs"]
mod formatting_emission;

#[path = "debug_tests/silent_omission.rs"]
mod silent_omission;

#[path = "debug_tests/tuple_flatten.rs"]
mod tuple_flatten;

#[path = "debug_tests/callback_liveness.rs"]
mod callback_liveness;

#[path = "debug_tests/named_tuples.rs"]
mod named_tuples;

#[path = "debug_tests/display_forwarding.rs"]
mod display_forwarding;

#[path = "debug_tests/unquoted_redaction.rs"]
mod unquoted_redaction;

#[path = "debug_tests/variant_literals.rs"]
mod variant_literals;

#[path = "debug_tests/variant_literal_options.rs"]
mod variant_literal_options;
