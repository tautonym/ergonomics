use super::*;

#[test]
fn unsupported_representations_have_focused_diagnostics() {
    for selected in [OwnershipTrait::Clone, OwnershipTrait::Copy] {
        assert!(error("union Storage { value: u64 }", selected).contains("not unions"));
        for source in [
            "#[repr(packed)] struct Packed(u8);",
            "#[repr(C, packed(2))] struct Packed { value: u16 }",
        ] {
            assert!(error(source, selected).contains("does not support #[repr(packed)]"));
        }
    }
}

#[test]
fn empty_bare_and_name_value_helpers_are_rejected() {
    for selected in [OwnershipTrait::Clone, OwnershipTrait::Copy] {
        let helper = selected.helper();
        assert!(error(&format!("#[{helper}] struct Item(u8);"), selected)
            .contains("with Rust where predicates"));
        assert!(error(
            &format!("#[{helper} = \"T: Clone\"] struct Item(u8);"),
            selected
        )
        .contains("with Rust where predicates"));
        assert!(error(&format!("#[{helper}()] struct Item(u8);"), selected).contains("empty #["));
    }
}

#[test]
fn duplicate_unknown_and_malformed_options_are_rejected() {
    for selected in [OwnershipTrait::Clone, OwnershipTrait::Copy] {
        let helper = selected.helper();
        for (attribute, expected) in [
            (
                format!("#[{helper}(bound())] #[{helper}(bound())]"),
                "use one #[",
            ),
            (format!("#[{helper}(bound(), bound())]"), "bound option"),
            (format!("#[{helper}(skip)]"), "unknown"),
            (
                format!("#[{helper}(bound = \"T: Clone\")]"),
                "expected bound(predicate",
            ),
            (format!("#[{helper}(bound)]"), "expected bound(predicate"),
        ] {
            assert!(error(&format!("{attribute} struct Item<T>(T);"), selected).contains(expected));
        }
        assert!(expand(
            syn::parse_str(&format!("#[{helper}(bound(T))] struct Item<T>(T);")).unwrap(),
            selected,
        )
        .is_err());
    }
}

#[test]
fn helpers_are_type_level_only() {
    for selected in [OwnershipTrait::Clone, OwnershipTrait::Copy] {
        let helper = selected.helper();
        for source in [
            format!("struct Item(#[{helper}(bound())] u8);"),
            format!("struct Item {{ #[{helper}(bound())] value: u8 }}"),
            format!("enum Item {{ #[{helper}(bound())] Value(u8) }}"),
            format!("enum Item {{ Value(#[{helper}(bound())] u8) }}"),
            format!("struct Item<#[{helper}(bound())] T>(T);"),
            format!("struct Item<#[{helper}(bound())] const N: usize>([u8; N]);"),
            format!("struct Item<#[{helper}(bound())] 'a>(&'a ());"),
        ] {
            assert!(error(&source, selected).contains("put #["));
        }
    }
}

#[test]
fn remaining_shape_conditions_have_a_deliberate_boundary() {
    for selected in [OwnershipTrait::Clone, OwnershipTrait::Copy] {
        for source in [
            "struct Item { #[cfg(feature = \"extra\")] value: u8 }",
            "enum Item { #[cfg(feature = \"extra\")] Value(u8), Empty }",
            "enum Item { Value(#[cfg_attr(feature = \"extra\", doc = \"extra\")] u8) }",
            "struct Item<#[cfg(feature = \"extra\")] T>(T);",
        ] {
            assert!(error(source, selected).contains("remaining conditional attributes"));
        }
    }
}

#[test]
fn clone_and_copy_options_are_independent() {
    let source = "#[clone(bound(T: Clone))] #[copy(bound(T: Copy))] struct Item<T>(T);";
    let clone = predicates(&expansion(source, OwnershipTrait::Clone));
    let copy = predicates(&expansion(source, OwnershipTrait::Copy));
    assert_eq!(clone, ["T : Clone", "Self : :: core :: marker :: Sized"]);
    assert_eq!(copy, ["T : Copy", "Self : :: core :: clone :: Clone"]);
}
