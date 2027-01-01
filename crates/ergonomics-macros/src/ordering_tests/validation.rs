use super::*;

#[test]
fn unsupported_packed_and_union_representations_have_focused_diagnostics() {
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
fn duplicate_unknown_and_malformed_helper_options_are_rejected() {
    for selected in TRAITS {
        let helper = selected.helper();
        for (attribute, expected) in [
            (
                format!("#[{helper}(bound())] #[{helper}(bound())]"),
                "use one #[",
            ),
            (format!("#[{helper}(bound(), bound())]"), "bound option"),
            (format!("#[{helper}(reverse)]"), "unknown"),
            (format!("#[{helper}(skip)]"), "unknown"),
            (format!("#[{helper}(compare_with = custom)]"), "unknown"),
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
            selected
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
fn opaque_discriminant_macros_are_rejected_at_any_syntax_depth() {
    for selected in TRAITS {
        for expression in [
            "discriminant!()",
            "{ let value = discriminant!(); value }",
            "{ discriminant!(); 2 }",
            "core::mem::size_of::<kind!()>() as isize",
            "{ const fn value() -> isize { discriminant!() } value() }",
            "{ macro_rules! value { () => { 2 } } value!() }",
        ] {
            // Check the boundary even for a one-variant enum, where an
            // expansion otherwise needs no numeric fallback today.
            let source = format!("enum Code {{ Value = {expression} }}");
            let message = error(&source, selected);
            assert!(
                message.contains("cannot replay macros"),
                "{expression}: {message}"
            );
            assert!(message.contains("named constant"));
        }
    }
}

#[test]
fn nested_attributes_cannot_hide_an_active_discriminant_macro() {
    for selected in TRAITS {
        for expression in [
            "{ #[derive(Custom)] struct Value; 1 }",
            "{ #[custom] const VALUE: isize = 1; VALUE }",
            "{ #[allow(unused_parens)] let value = (1); value }",
        ] {
            let source = format!("enum Code {{ First = {expression}, Next }}");
            assert!(error(&source, selected).contains("cannot replay macros, attributes"));
        }
    }
}

#[test]
fn opaque_verbatim_discriminant_tokens_have_the_same_escape_hatch() {
    let mut input: DeriveInput = syn::parse_str("enum Code { A = 1, B }").unwrap();
    let Data::Enum(data) = &mut input.data else {
        unreachable!()
    };
    data.variants[0].discriminant.as_mut().unwrap().1 = syn::Expr::Verbatim(quote!(unknown syntax));
    for selected in TRAITS {
        let error = expand(input.clone(), selected).unwrap_err().to_string();
        assert!(error.contains("unparsed tokens"));
        assert!(error.contains("named constant"));
    }
}

#[test]
fn ordinary_constant_paths_functions_blocks_and_owner_self_remain_available() {
    for selected in TRAITS {
        for expression in [
            "BASE",
            "some::BASE",
            "Self::BASE",
            "(Self::BASE + 100)",
            "some::discriminant()",
            "{ const fn value() -> isize { 2 } value() }",
            "{ let value: isize = 3; value + 1 }",
        ] {
            let source = format!("enum Code {{ First = {expression}, Next }}");
            let file = expansion(&source, selected);
            assert!(body(&file).contains("const { let ["));
        }
    }
}
