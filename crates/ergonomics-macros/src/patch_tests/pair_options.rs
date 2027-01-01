//! Pair dispatch is explicitly selected and reserves only its requested surface.

use super::{generated, methods, quote, rejects};

#[test]
fn pair_requires_one_valueless_flag_and_an_error_type() {
    for (policy, message) in [
        (
            quote!(lookup(pair)),
            "requires an explicit `error = ErrorType`",
        ),
        (quote!(lookup(error = E, pair = true)), "`pair` is a flag"),
        (quote!(lookup(error = E, pair())), "`pair` is a flag"),
        (
            quote!(lookup(error = E, pair, pair)),
            "duplicate Patch lookup `pair`",
        ),
    ] {
        rejects(
            quote! {
                #[patch(#policy)]
                struct Config { #[patch(key = "VALUE", parse = read)] value: u8 }
            },
            message,
        );
    }
}

#[test]
fn pair_name_remains_available_until_opted_in() {
    let file = generated(quote! {
        #[patch(lookup(error = E))]
        struct Config { #[patch(key = "VALUE", parse = read)] try_from_pair: u8 }
    });
    let functions = methods(&file, "ConfigPatch");
    let setter = functions
        .iter()
        .find(|item| item.sig.ident == "try_from_pair")
        .unwrap();
    assert!(setter.sig.receiver().is_some());
    rejects(
        quote! {
            #[patch(lookup(error = E, pair))]
            struct Config { #[patch(key = "VALUE", parse = read)] try_from_pair: u8 }
        },
        "`try_from_pair` is reserved or requested more than once",
    );
}

#[test]
fn pair_flag_order_and_trailing_comma_are_accepted() {
    for policy in [quote!(error = E, pair), quote!(pair, error = E,)] {
        let file = generated(quote! {
            #[patch(lookup(#policy))]
            struct Config { #[patch(key = "VALUE", parse = read)] value: u8 }
        });
        let functions = methods(&file, "ConfigPatch");
        let pair = functions
            .iter()
            .find(|item| item.sig.ident == "try_from_pair")
            .unwrap();
        assert!(pair.sig.receiver().is_none());
        assert_eq!(pair.sig.inputs.len(), 2);
        assert_eq!(pair.sig.generics.params.len(), 1);
    }
}
