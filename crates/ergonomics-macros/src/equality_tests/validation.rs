use super::*;

#[test]
fn unsupported_representations_have_focused_diagnostics() {
    for selected in TRAITS {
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
fn empty_bare_and_name_value_helpers_have_clear_diagnostics() {
    for selected in TRAITS {
        let helper = selected.helper();
        for attribute in [
            format!("#[{helper}]"),
            format!("#[{helper} = \"T: Selected\"]"),
        ] {
            assert!(error(&format!("{attribute} struct Key(u8);"), selected)
                .contains("with Rust where predicates"));
        }
        assert!(error(&format!("#[{helper}()] struct Key(u8);"), selected).contains("empty #["));
    }
}

#[test]
fn duplicate_unknown_and_malformed_options_are_rejected() {
    for selected in TRAITS {
        let helper = selected.helper();
        for (attribute, expected) in [
            (
                format!("#[{helper}(bound())] #[{helper}(bound())]"),
                "use one #[",
            ),
            (format!("#[{helper}(bound(), bound())]"), "bound option"),
            (format!("#[{helper}(skip)]"), "unknown"),
            (
                format!("#[{helper}(bound = \"T: Selected\")]"),
                "expected bound(predicate",
            ),
            (format!("#[{helper}(bound)]"), "expected bound(predicate"),
        ] {
            assert!(error(&format!("{attribute} struct Key<T>(T);"), selected).contains(expected));
        }
        assert!(expand(
            syn::parse_str(&format!("#[{helper}(bound(T))] struct Key<T>(T);")).unwrap(),
            selected,
        )
        .is_err());
    }
}

#[test]
fn bound_helpers_are_type_level_only() {
    for selected in TRAITS {
        let helper = selected.helper();
        for source in [
            format!("struct Key(#[{helper}(bound())] u8);"),
            format!("struct Key {{ #[{helper}(bound())] value: u8 }}"),
            format!("enum Key {{ #[{helper}(bound())] Value(u8) }}"),
            format!("enum Key {{ Value(#[{helper}(bound())] u8) }}"),
            format!("struct Key<#[{helper}(bound())] T>(T);"),
            format!("struct Key<#[{helper}(bound())] const N: usize>([u8; N]);"),
            format!("struct Key<#[{helper}(bound())] 'a>(&'a ());"),
        ] {
            assert!(error(&source, selected).contains("put #["));
        }
    }
}

#[test]
fn remaining_shape_conditions_have_a_deliberate_boundary() {
    for selected in TRAITS {
        for source in [
            "struct Key { #[cfg(feature = \"extra\")] value: u8 }",
            "enum Key { #[cfg(feature = \"extra\")] Value(u8), Empty }",
            "enum Key { Value(#[cfg_attr(feature = \"extra\", doc = \"extra\")] u8) }",
            "struct Key<#[cfg(feature = \"extra\")] T>(T);",
        ] {
            assert!(error(source, selected).contains("remaining conditional attributes"));
        }
    }
}

#[test]
fn all_three_bound_policies_remain_independent() {
    let source = "#[partial_eq(bound(T: Compare))] #[eq(bound(T: Total))] #[hash(bound(T: Digest))] struct Key<T>(T);";
    let partial = expansion(source, EqualityTrait::PartialEq);
    let eq = expansion(source, EqualityTrait::Eq);
    let hash = expansion(source, EqualityTrait::Hash);
    assert_eq!(predicates(implementation(&partial)), ["T : Compare"]);
    assert_eq!(
        predicates(implementation(&eq)),
        ["T : Total", "Self : :: core :: cmp :: PartialEq"]
    );
    assert_eq!(predicates(implementation(&hash)), ["T : Digest"]);
    assert_eq!(partial.items.len(), 1);
    assert_eq!(hash.items.len(), 1);
}
