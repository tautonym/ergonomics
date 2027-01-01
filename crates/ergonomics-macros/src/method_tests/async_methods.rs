use syn::ItemFn;

use super::{generated, rejected, tokens};

#[test]
fn async_wrapper_awaits_exactly_one_module_qualified_call() {
    let source = "pub async fn send(owner: &Owner, send: u8) -> Result<u8, Error> { transport(owner, send).await }";
    let original: ItemFn = syn::parse_str(source).unwrap();
    let (retained, implementation, method) = generated("", source);
    assert_eq!(retained, original);
    assert_eq!(method.sig.asyncness, original.sig.asyncness);
    assert_eq!(method.sig.output, original.sig.output);
    assert_eq!(method.vis, original.vis);
    assert!(implementation.generics.params.is_empty());
    assert_eq!(
        tokens(&method.block),
        "{ self :: send (self , send) . await }"
    );
}

#[test]
fn async_receiver_shapes_and_lifetimes_are_retained() {
    for (parameter, expected) in [
        ("owner: Owner", "self"),
        ("mut owner: Owner", "self"),
        ("owner: &Owner", "& self"),
        ("owner: &mut Owner", "& mut self"),
        ("owner: &'owner Owner", "& 'owner self"),
        ("mut owner: &'owner mut Owner", "& 'owner mut self"),
    ] {
        let source = format!("async fn act<'owner>({parameter}) {{}}");
        let (_, _, method) = generated("", &source);
        assert_eq!(tokens(&method.sig.inputs[0]), expected);
        assert!(method.sig.asyncness.is_some());
        assert_eq!(tokens(&method.block), "{ self :: act (self) . await }");
    }
}

#[test]
fn async_method_generics_are_not_promoted_to_impl_or_strengthened() {
    let source = "async fn apply<'a, T: ?Sized, U, const N: usize>(owner: &'a Owner, value: &'a T, map: impl FnOnce(&'a T) -> U) -> (U, [u8; N]) where U: 'a { todo!() }";
    let (original, implementation, method) = generated("name = mapped", source);
    assert!(implementation.generics.params.is_empty());
    assert_eq!(method.sig.generics, original.sig.generics);
    assert_eq!(method.sig.output, original.sig.output);
    assert_eq!(method.sig.ident, "mapped");
    assert_eq!(
        tokens(&method.block),
        "{ self :: apply :: < T , U , { N } > (self , value , map) . await }"
    );
}

#[test]
fn async_reviewed_attributes_preserve_narrow_deprecation_allowance() {
    let source = r#"
        #[doc = "observe"]
        #[must_use]
        #[deprecated(note = "legacy")]
        #[inline]
        #[cold]
        #[allow(unused)]
        pub(crate) async fn value(owner: &Owner) -> u8 { 7 }
    "#;
    let (original, _, method) = generated("", source);
    assert_eq!(method.attrs, original.attrs);
    assert_eq!(
        tokens(&method.block),
        "{ # [allow (deprecated)] { self :: value (self) . await } }"
    );
}

#[test]
fn async_track_caller_has_an_explicit_rejection_policy() {
    rejected(
        "",
        "#[track_caller] async fn act(owner: &Owner) {}",
        "method does not support track_caller on async functions; caller tracking is ineffective for native async functions",
    );
}

#[test]
fn async_support_keeps_generic_root_and_precise_capture_boundaries() {
    rejected(
        "",
        "async fn act<T>(owner: T) {}",
        "does not support generic receiver owners",
    );
    for output in [
        "impl Clone + use<>",
        "Option<impl Clone + use<>>",
        "(u8, impl Clone + use<>)",
    ] {
        rejected(
            "",
            &format!("async fn act(owner: &Owner) -> {output} {{ todo!() }}"),
            "method outputs do not support precise capture bounds",
        );
    }
}

#[test]
fn async_unsafe_extern_and_variadic_signatures_remain_rejected() {
    for source in [
        "async unsafe fn act(owner: &Owner) {}",
        "async extern \"C\" fn act(owner: &Owner) {}",
        "async fn act(owner: &Owner, ...) {}",
    ] {
        rejected("", source, "requires a safe Rust function");
    }
}
