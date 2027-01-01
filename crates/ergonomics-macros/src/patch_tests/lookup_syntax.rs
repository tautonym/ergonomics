use super::{generated, quote, rejects};
use crate::patch::{lookup, normalize, FieldOptions};
use std::collections::HashMap;

#[test]
fn opaque_parser_arguments_and_lookup_errors_are_rejected() {
    rejects(
        quote! {
            #[patch(lookup(error = error_type!()))]
            struct Options { #[patch(key = "A", parse = read)] value: u8 }
        },
        "lookup declarations do not support opaque macro input",
    );
    rejects(
        quote! {
            #[patch(lookup(error = Error))]
            struct Options {
                #[patch(key = "A", parse = read::<{ hidden!() }>)] value: u8,
            }
        },
        "lookup declarations do not support opaque macro input",
    );
}

#[test]
fn nested_attributes_cannot_hide_relocated_policy() {
    rejects(
        quote! {
            #[patch(lookup(error = Error))]
            struct Options {
                #[patch(key = "A", parse = read::<{ #[cfg(any())] let hidden = 1; 2 }>)]
                value: u8,
            }
        },
        "lookup declarations do not support attributes inside relocated syntax",
    );
    rejects(
        quote! {
            #[patch(lookup(error = [u8; { #[doc = "hidden"] let size = 1; size }]))]
            struct Options { #[patch(key = "A", parse = read)] value: u8 }
        },
        "lookup declarations do not support attributes inside relocated syntax",
    );
}

#[test]
fn nonempty_opaque_error_syntax_is_not_assumed_to_be_scope_free() {
    let mut error = Some(syn::Type::Verbatim(quote!(future_type!(Self))));
    let owner = syn::parse_quote!(Owner);
    let mut normalizer = normalize::Normalize::new(&owner);
    let failure = lookup::validation::normalize_error(&mut error, &mut normalizer)
        .expect_err("opaque type syntax");
    assert!(failure.to_string().contains("do not support opaque syntax"));
}

#[test]
fn parser_path_attributes_are_checked_even_when_received_as_ast() {
    let mut parse: syn::ExprPath = syn::parse_quote!(read);
    parse.attrs.push(syn::parse_quote!(#[doc = "hidden"]));
    let failure = check_parser(parse)
        .err()
        .expect("attribute-bearing parser path");
    assert!(failure
        .to_string()
        .contains("attributes inside relocated syntax"));
}

#[test]
fn parser_const_opaque_expressions_are_checked_recursively() {
    let mut parse: syn::ExprPath = syn::parse_quote!(read::<{ 1 }>);
    let syn::PathArguments::AngleBracketed(arguments) = &mut parse.path.segments[0].arguments
    else {
        panic!("parser generic arguments");
    };
    arguments.args[0] = syn::GenericArgument::Const(syn::Expr::Verbatim(quote!(future Self)));
    let failure = check_parser(parse).err().expect("opaque const argument");
    assert!(failure.to_string().contains("do not support opaque syntax"));
}

#[test]
fn aliases_module_paths_and_explicit_local_items_are_valid_boundaries() {
    generated(quote! {
        #[patch(lookup(error = ErrorAlias))]
        struct Options {
            #[patch(key = "A", parse = self::read::<{ fn count() -> usize { 1 } count() }>)]
            value: ValueAlias,
        }
    });
}

fn check_parser(parse: syn::ExprPath) -> syn::Result<Option<crate::patch::KeyParser>> {
    let mut options = FieldOptions {
        key: Some(syn::parse_quote!("A")),
        parse: Some(parse),
        ..FieldOptions::default()
    };
    let owner = syn::parse_quote!(Owner);
    let field = syn::parse_quote!(u8);
    let mut normalizer = normalize::Normalize::new(&owner);
    lookup::validation::field(
        &mut options,
        true,
        &field,
        &mut normalizer,
        &mut HashMap::new(),
    )
}
