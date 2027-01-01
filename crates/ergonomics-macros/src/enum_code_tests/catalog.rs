use super::catalog_support::{constant, matched, method};
use super::{generated, inherent, quote, traits, ToTokens};

#[test]
fn catalog_adds_only_selected_owner_visible_constants_and_const_methods() {
    for (visibility, expected) in [
        (quote!(), ""),
        (quote!(pub), "pub"),
        (quote!(pub(crate)), "pub (crate)"),
        (quote!(pub(super)), "pub (super)"),
        (quote!(pub(in crate::domain)), "pub (in crate :: domain)"),
    ] {
        let file = generated(quote! {
            #[code(catalog)] #visibility enum Mode { #[code("ready")] Ready }
        });
        let item = inherent(&file);
        assert_eq!(item.items.len(), 7);
        for name in ["COUNT", "ALL"] {
            assert_eq!(
                constant(&file, name).vis.to_token_stream().to_string(),
                expected
            );
        }
        for name in ["index", "from_index"] {
            let method = method(&file, name);
            assert_eq!(method.vis.to_token_stream().to_string(), expected);
            assert!(method.sig.constness.is_some());
            assert!(method.sig.generics.params.is_empty());
            assert!(method.sig.generics.where_clause.is_none());
        }
        assert!(traits(&file).is_empty());
    }
}

#[test]
fn owned_catalog_uses_a_literal_length_and_constructs_variants_in_declaration_order() {
    let file = generated(quote! {
        #[code(catalog)]
        #[repr(i16)]
        enum Mode {
            #[code("z", alias = "old-z")] Last = 17,
            #[code("a")] First = -8,
            #[code("m", alias = "old-m", alias = "other-m")] Middle = 100,
        }
    });
    let all = constant(&file, "ALL");
    assert_eq!(all.ty.to_token_stream().to_string(), "[Self ; 3usize]");
    assert_eq!(
        all.expr.to_token_stream().to_string(),
        "[Self :: Last , Self :: First , Self :: Middle]"
    );
    let count = constant(&file, "COUNT");
    assert_eq!(
        count.ty.to_token_stream().to_string(),
        ":: core :: primitive :: usize"
    );
    assert_eq!(count.expr.to_token_stream().to_string(), "3usize");
    assert_eq!(
        constant(&file, "CODES").expr.to_token_stream().to_string(),
        "& [\"z\" , \"a\" , \"m\"]"
    );
}

#[test]
fn indexes_borrow_and_use_dense_positions_independent_of_discriminants() {
    let file = generated(quote! {
        #[code(catalog)] enum Mode {
            #[code("late")] Late = 40,
            #[code("early")] Early = -20,
        }
    });
    let index = method(&file, "index");
    assert_eq!(index.sig.inputs.to_token_stream().to_string(), "& self");
    assert_eq!(
        index.sig.output.to_token_stream().to_string(),
        "-> :: core :: primitive :: usize"
    );
    let expression = matched(index);
    let arms: Vec<_> = expression
        .arms
        .iter()
        .map(|arm| {
            (
                arm.pat.to_token_stream().to_string(),
                arm.body.to_token_stream().to_string(),
            )
        })
        .collect();
    assert_eq!(
        arms,
        [
            ("Self :: Late".into(), "0usize".into()),
            ("Self :: Early".into(), "1usize".into())
        ]
    );
    assert_eq!(expression.expr.to_token_stream().to_string(), "self");
}

#[test]
fn reverse_lookup_constructs_only_known_variants_and_has_an_empty_fallback() {
    let file = generated(quote! {
        #[code(catalog)] enum Mode {
            #[code("late", alias = "old")] Late = 40,
            #[code("early")] Early = -20,
        }
    });
    let lookup = method(&file, "from_index");
    assert_eq!(
        lookup.sig.output.to_token_stream().to_string(),
        "-> :: core :: option :: Option < Self >"
    );
    let expression = matched(lookup);
    assert_eq!(expression.arms.len(), 3);
    for (arm, (index, variant)) in expression.arms.iter().zip([(0, "Late"), (1, "Early")]) {
        assert_eq!(
            arm.pat.to_token_stream().to_string(),
            format!("{index}usize")
        );
        assert_eq!(
            arm.body.to_token_stream().to_string(),
            format!(":: core :: option :: Option :: Some (Self :: {variant})")
        );
    }
    let unknown = expression.arms.last().unwrap();
    assert!(matches!(unknown.pat, syn::Pat::Wild(_)));
    assert_eq!(
        unknown.body.to_token_stream().to_string(),
        ":: core :: option :: Option :: None"
    );
}

#[test]
fn catalog_keeps_authored_generics_without_added_bounds_or_generic_lengths() {
    let file = generated(quote! {
        #[code(catalog, from_str)]
        enum Mode<const ModeParseError: usize = 4> where [u8; ModeParseError]: Sized {
            #[code("ready")] Ready,
        }
    });
    let item = inherent(&file);
    assert_eq!(
        item.self_ty.to_token_stream().to_string(),
        "Mode < { ModeParseError } >"
    );
    assert_eq!(
        item.generics.where_clause.to_token_stream().to_string(),
        "where [u8 ; ModeParseError] : Sized"
    );
    assert_eq!(
        constant(&file, "ALL").ty.to_token_stream().to_string(),
        "[Self ; 1usize]"
    );
    for name in ["index", "from_index"] {
        assert!(method(&file, name).sig.generics.where_clause.is_none());
    }
}
