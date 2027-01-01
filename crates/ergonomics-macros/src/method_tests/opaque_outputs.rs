use syn::ItemFn;

use super::{generated, rejected, tokens};

#[test]
fn ordinary_opaque_outputs_retain_the_original_function_and_one_forwarding_call() {
    for output in [
        "impl Iterator<Item = u8> + DoubleEndedIterator + Clone",
        "Option<impl Iterator<Item = u8>>",
        "Result<impl Iterator<Item = impl Copy>, Error>",
        "(impl Copy, impl core::fmt::Debug)",
        "impl core::future::Future<Output = Result<u8, Error>> + Send",
    ] {
        let source = format!("pub fn values(owner: &Owner) -> {output} {{ todo!() }}");
        let original: ItemFn = syn::parse_str(&source).unwrap();
        let (retained, implementation, method) = generated("", &source);
        assert_eq!(retained, original);
        assert_eq!(method.sig.output, original.sig.output);
        assert_eq!(method.sig.generics, original.sig.generics);
        assert_eq!(tokens(&method.block), "{ self :: values (self) }");
        assert!(implementation.generics.params.is_empty());
    }
}

#[test]
fn async_opaque_payloads_retain_one_await_and_the_authored_output() {
    for output in [
        "impl Iterator<Item = u8>",
        "Result<impl Iterator<Item = impl Copy>, Error>",
        "(u8, impl Clone)",
    ] {
        let source = format!("async fn values(owner: &Owner) -> {output} {{ todo!() }}");
        let (original, _, method) = generated("", &source);
        assert_eq!(method.sig.output, original.sig.output);
        assert_eq!(method.sig.asyncness, original.sig.asyncness);
        assert_eq!(tokens(&method.block), "{ self :: values (self) . await }");
    }
}

#[test]
fn owner_and_method_parameters_keep_their_authored_opaque_bounds() {
    let source = "fn values<'a, T, U, const N: usize>(owner: &'a Bag<T, N>, convert: U) -> impl Iterator<Item = &'a T> + 'a where T: 'a, U: Fn(&T) -> bool + 'a { todo!() }";
    let (original, implementation, method) = generated("name = selected", source);
    assert_eq!(method.sig.output, original.sig.output);
    assert_eq!(method.sig.ident, "selected");
    assert_eq!(tokens(&implementation.generics), "< T , const N : usize >");
    assert_eq!(tokens(&method.sig.generics), "< 'a , U >");
    assert_eq!(
        method.sig.generics.where_clause,
        original.sig.generics.where_clause
    );
    assert_eq!(
        tokens(&method.block),
        "{ self :: values :: < T , U , { N } > (self , convert) }"
    );
}

#[test]
fn constness_and_call_attributes_are_preserved_for_opaque_outputs() {
    let source = "#[must_use] #[inline] pub const fn selected(owner: &Owner) -> impl Copy { 7u8 }";
    let (original, _, method) = generated("", source);
    assert_eq!(method.attrs, original.attrs);
    assert_eq!(method.sig.constness, original.sig.constness);
    assert_eq!(method.sig.output, original.sig.output);
    assert_eq!(method.vis, original.vis);
}

#[test]
fn opacity_does_not_hide_invalid_visible_signature_types() {
    for (output, expected) in [
        ("impl Iterator<Item = _>", "replace _ with a named type"),
        (
            "impl Iterator<Item = payload!()>",
            "do not support type macros",
        ),
        (
            "impl Iterator<Item = impl Copy + use<>>",
            "method outputs do not support precise capture bounds",
        ),
    ] {
        rejected(
            "",
            &format!("fn values(owner: &Owner) -> {output} {{ todo!() }}"),
            expected,
        );
    }
}

#[test]
fn consuming_lifetime_owners_still_require_visible_output_lifetimes() {
    rejected(
        "",
        "fn values<'a, T>(owner: View<'a, T>) -> impl Iterator<Item = &T> { todo!() }",
        "consuming methods on lifetime-bearing generic owners require explicit output lifetimes",
    );
}
