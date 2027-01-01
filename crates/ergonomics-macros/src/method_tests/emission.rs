use syn::{FnArg, ItemFn, Pat};

use super::{generated, tokens};

#[test]
fn original_function_retains_its_body_patterns_attributes_and_signature() {
    let source = r#"
        /// Keep the caller's function intact.
        #[allow(non_snake_case)]
        #[must_use]
        pub(crate) fn apply<'a, T, const N: usize>(
            mut owner: Owner, mut input: &'a [T; N],
        ) -> Owner where T: Clone {
            input = input;
            owner.apply(input);
            owner
        }
    "#;
    let original: ItemFn = syn::parse_str(source).unwrap();
    let (retained, implementation, method) = generated("", source);
    assert_eq!(retained, original);
    assert_eq!(method.attrs, original.attrs);
    assert_eq!(method.vis, original.vis);
    assert_eq!(method.sig.generics, original.sig.generics);
    assert_eq!(method.sig.output, original.sig.output);
    assert!(implementation.generics.params.is_empty());
    assert_eq!(tokens(&method.sig.inputs[0]), "self");
    let FnArg::Typed(argument) = &method.sig.inputs[1] else {
        panic!("named input")
    };
    let Pat::Ident(binding) = argument.pat.as_ref() else {
        panic!("simple input")
    };
    assert!(binding.mutability.is_none());
}

#[test]
fn receiver_shapes_preserve_borrows_and_explicit_lifetimes() {
    for (parameter, expected) in [
        ("owner: Owner", "self"),
        ("mut owner: Owner", "self"),
        ("owner: &Owner", "& self"),
        ("mut owner: &mut Owner", "& mut self"),
        ("owner: &'owner Owner", "& 'owner self"),
        ("owner: &'owner mut Owner", "& 'owner mut self"),
    ] {
        let source = format!("fn act<'owner>({parameter}) {{}}");
        let (_, implementation, method) = generated("", &source);
        assert_eq!(tokens(&implementation.self_ty), "Owner");
        assert_eq!(tokens(&method.sig.inputs[0]), expected);
    }
}

#[test]
fn qualified_and_parenthesized_owners_resolve_in_the_original_module() {
    for (owner, expected) in [
        ("crate::model::Owner", "crate :: model :: Owner"),
        ("self::Owner", "self :: Owner"),
        ("super::Owner", "super :: Owner"),
        ("(Owner)", "Owner"),
        ("r#Owner", "r#Owner"),
        ("::Owner", ":: Owner"),
    ] {
        let source = format!("fn act(owner: &({owner})) {{}}");
        let (_, implementation, _) = generated("", &source);
        assert_eq!(tokens(&implementation.self_ty), expected);
    }
}

#[test]
fn explicit_type_and_const_forwarding_leaves_lifetimes_inferred() {
    let source = "fn collect<'a, T: Clone, const N: usize>(owner: &'a Owner, values: impl IntoIterator<Item = T>) -> [T; N] where T: 'a { todo!() }";
    let (_, _, method) = generated("", source);
    assert_eq!(
        tokens(&method.block),
        "{ self :: collect :: < T , { N } > (self , values) }"
    );
    assert_eq!(method.sig.generics.params.len(), 3);
    assert!(tokens(&method.sig.inputs[1]).contains("impl IntoIterator"));
}

#[test]
fn alias_and_raw_identifiers_change_only_the_generated_method_name() {
    let (original, _, method) = generated(
        "name = r#type,",
        "pub fn into_value(owner: Owner) -> Owner { owner }",
    );
    assert_eq!(original.sig.ident, "into_value");
    assert_eq!(method.sig.ident.to_string(), "r#type");
    assert_eq!(tokens(&method.block), "{ self :: into_value (self) }");
}

#[test]
fn module_qualified_dispatch_avoids_named_argument_and_const_shadowing() {
    for (source, expected) in [
        (
            "fn apply(owner: &Owner, apply: usize) -> usize { apply }",
            "{ self :: apply (self , apply) }",
        ),
        (
            "fn apply<const apply: usize>(owner: &Owner) -> usize { apply }",
            "{ self :: apply :: < { apply } > (self) }",
        ),
    ] {
        let (_, _, method) = generated("", source);
        assert_eq!(tokens(&method.block), expected);
    }
}

#[test]
fn constness_visibility_and_reviewed_attributes_reach_both_call_forms() {
    let source = r#"
        #[doc = "Get the value."]
        #[must_use = "observe the value"]
        #[deprecated(note = "legacy")]
        #[track_caller]
        #[inline]
        #[cold]
        #[allow(dead_code)]
        #[warn(unused_variables)]
        #[deny(unused_mut)]
        #[forbid(unsafe_code)]
        pub(super) const fn value(owner: &Owner) -> u32 { owner.0 }
    "#;
    let (original, _, method) = generated("", source);
    assert_eq!(method.attrs, original.attrs);
    assert_eq!(method.attrs.len(), 10);
    assert_eq!(method.sig.constness, original.sig.constness);
    assert_eq!(tokens(&method.vis), "pub (super)");
    assert_eq!(
        tokens(&method.block),
        "{ # [allow (deprecated)] { self :: value (self) } }"
    );
    assert_eq!(tokens(&original.block), "{ owner . 0 }");
}

#[test]
fn parameter_and_generic_lint_attributes_stay_at_their_authored_sites() {
    let source = "fn value<#[allow(unused)] T>(#[allow(unused)] owner: &Owner, #[allow(unused_mut)] mut value: T) -> T { value }";
    let (original, _, method) = generated("", source);
    let FnArg::Typed(original_receiver) = &original.sig.inputs[0] else {
        panic!("function parameter")
    };
    let FnArg::Receiver(receiver) = &method.sig.inputs[0] else {
        panic!("method receiver")
    };
    assert_eq!(receiver.attrs, original_receiver.attrs);
    assert_eq!(method.sig.generics.params, original.sig.generics.params);
    let FnArg::Typed(original_value) = &original.sig.inputs[1] else {
        panic!("function value")
    };
    let FnArg::Typed(value) = &method.sig.inputs[1] else {
        panic!("method value")
    };
    assert_eq!(value.attrs, original_value.attrs);
}

#[test]
fn explicit_output_borrows_are_not_rewritten_to_method_elision() {
    let source = "fn find<'a>(owner: &'a Owner, key: &str) -> Option<&'a str> { todo!() }";
    let (original, _, method) = generated("", source);
    assert_eq!(method.sig.output, original.sig.output);
    assert_eq!(method.sig.generics, original.sig.generics);
    assert_eq!(tokens(&method.sig.inputs[0]), "& 'a self");
    assert_eq!(tokens(&method.sig.inputs[1]), "key : & str");
}
