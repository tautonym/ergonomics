use super::*;

#[test]
fn only_nonempty_authored_predicates_add_a_private_liveness_proof() {
    for selected in [OwnershipTrait::Clone, OwnershipTrait::Copy] {
        let helper = selected.helper();
        for (attribute, count) in [
            (String::new(), 1),
            (format!("#[{helper}(bound())]"), 1),
            (format!("#[{helper}(bound(T: Policy))]"), 2),
        ] {
            let source = format!("{attribute} struct Owner<T>(T);");
            let file: syn::File =
                syn::parse2(expand(syn::parse_str(&source).unwrap(), selected).unwrap()).unwrap();
            assert_eq!(file.items.len(), count);
            let syn::Item::Impl(implementation) = &file.items[0] else {
                panic!("the standard trait implementation stays first");
            };
            assert_eq!(
                implementation.attrs,
                [parse_quote!(#[automatically_derived])]
            );
            if count == 2 {
                assert!(matches!(file.items[1], syn::Item::Const(_)));
            }
        }
    }
    let file: syn::File = syn::parse2(
        expand(
            parse_quote!(
                #[clone(bound(__ErgonomicsExplicitBounds0: Clone))]
                struct Owner<__ErgonomicsExplicitBounds0>(__ErgonomicsExplicitBounds0);
            ),
            OwnershipTrait::Clone,
        )
        .unwrap(),
    )
    .unwrap();
    let proof = file.items[1].to_token_stream().to_string();
    assert!(proof.contains("trait __ErgonomicsExplicitBounds1"));
}

#[test]
fn ordinary_struct_and_enum_shapes_emit_parseable_trait_impls() {
    for source in [
        "struct Unit;",
        "struct EmptyTuple();",
        "struct EmptyNamed {}",
        "pub struct Record<T> { value: T, count: u8 }",
        "struct Tuple<'a, T: ?Sized, const N: usize>(&'a T, [u8; N]);",
        "enum Empty {}",
        "enum Event<T> { Unit, Tuple(T), Named { value: T, count: u8 }, EmptyTuple(), EmptyNamed {} }",
        "#[repr(u8)] enum Code { First = 2, Last = 9 }",
        "enum Raw { r#type { r#match: u8 }, r#loop(u8) }",
    ] {
        for selected in [OwnershipTrait::Clone, OwnershipTrait::Copy] {
            let implementation = expansion(source, selected);
            assert_eq!(
                implementation.trait_.as_ref().unwrap().1,
                selected.path()
            );
            assert!(implementation
                .attrs
                .iter()
                .any(|attribute| attribute.path().is_ident("automatically_derived")));
        }
    }
}

#[test]
fn clone_bounds_use_complete_field_types_not_generic_parameters() {
    let implementation = expansion(
        "struct Handle<'a, T: ?Sized, F, const N: usize> { shared: Arc<T>, view: &'a T, callback: fn() -> F, tag: PhantomData<F>, bytes: [u8; N] }",
        OwnershipTrait::Clone,
    );
    assert_eq!(
        predicates(&implementation),
        [
            "Arc < T > : :: core :: clone :: Clone",
            "& 'a T : :: core :: clone :: Clone",
            "fn () -> F : :: core :: clone :: Clone",
            "PhantomData < F > : :: core :: clone :: Clone",
            "[u8 ; N] : :: core :: clone :: Clone",
            "Self : :: core :: marker :: Sized",
        ]
    );
}

#[test]
fn copy_is_only_a_marker_impl_conditional_on_the_existing_clone_impl() {
    let implementation = expansion("struct View<'a, T: ?Sized>(&'a T);", OwnershipTrait::Copy);
    assert!(implementation.items.is_empty());
    assert_eq!(
        predicates(&implementation),
        [
            "& 'a T : :: core :: marker :: Copy",
            "Self : :: core :: clone :: Clone",
        ]
    );
}

#[test]
fn clone_calls_each_field_once_and_does_not_override_clone_from() {
    let implementation = expansion(
        "struct Record { first: A, second: B, third: C }",
        OwnershipTrait::Clone,
    );
    assert_eq!(implementation.items.len(), 1);
    let syn::ImplItem::Fn(method) = &implementation.items[0] else {
        panic!("one clone method");
    };
    assert_eq!(method.sig.ident, "clone");
    let body = method.block.to_token_stream().to_string();
    for (field, ty) in [("first", "A"), ("second", "B"), ("third", "C")] {
        assert_eq!(
            body.matches(&format!(
                "< {ty} as :: core :: clone :: Clone > :: clone (& self . {field})"
            ))
            .count(),
            1
        );
    }
    assert!(body.find("self . first").unwrap() < body.find("self . second").unwrap());
    assert!(body.find("self . second").unwrap() < body.find("self . third").unwrap());
    assert!(!body.contains("* self"));
}

#[test]
fn empty_enum_matches_its_uninhabited_referent() {
    let output = expansion("enum Empty {}", OwnershipTrait::Clone)
        .to_token_stream()
        .to_string();
    assert!(output.contains("match * self { }"));
    assert!(!output.contains("unreachable"));
}
