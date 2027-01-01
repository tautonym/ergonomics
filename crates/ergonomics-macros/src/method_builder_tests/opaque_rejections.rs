use super::*;

#[test]
fn rejects_wrapped_or_nested_anonymous_inputs() {
    for ty in [
        quote!(Option<impl Copy>),
        quote!(&'static impl AsRef<str>),
        quote!((impl Copy, u8)),
        quote!(impl Iterator<Item = impl Copy>),
        quote!(impl Iterator<Item: Into<impl Copy>>),
    ] {
        assert!(
            rejection(quote! { impl Worker { #[builder] fn read(&self, value: #ty) {} } })
                .contains("must be top-level; nested impl Trait is unsupported")
        );
    }
}

#[test]
fn rejects_anonymous_input_defaults() {
    for option in [quote!(default), quote!(default = 7)] {
        assert!(rejection(quote! {
            impl Worker { #[builder] fn read(&self, #[builder(#option)] value: impl Copy) {} }
        })
        .contains("impl Trait method inputs are required; builder defaults are unsupported"));
    }
}

#[test]
fn rejects_builder_conversion_on_anonymous_input() {
    assert!(rejection(quote! {
        impl Worker { #[builder] fn read(&self, #[builder(into)] value: impl Into<String>) {} }
    })
    .contains("put Into<T> in the authored bound"));
}

#[test]
fn rejects_unsized_anonymous_values() {
    assert!(rejection(quote! {
        impl Worker { #[builder] fn read(&self, value: impl AsRef<str> + ?Sized) {} }
    })
    .contains("impl Trait method inputs require Sized values"));
}

#[test]
fn rejects_precise_captures_in_input_bounds() {
    assert!(rejection(quote! {
        impl Worker { #[builder] fn read(&self, value: impl Copy + use<>) {} }
    })
    .contains("impl Trait method inputs do not support precise-capture"));
}

#[test]
fn anonymous_bounds_retain_named_lifetime_requirements() {
    for ty in [quote!(impl AsRef<&str>), quote!(impl Copy + '_)] {
        assert!(rejection(quote! {
            impl Worker { #[builder] fn read(&self, value: #ty) {} }
        })
        .contains("inputs require explicit named lifetimes"));
    }
}

#[test]
fn anonymous_bounds_reject_type_macros() {
    assert!(rejection(quote! {
        impl Worker { #[builder] fn read(&self, value: impl Iterator<Item = Element!()>) {} }
    })
    .contains("signatures do not support type macros"));
}
