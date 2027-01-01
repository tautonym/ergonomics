use super::*;

#[test]
fn the_group_option_names_exactly_one_trait() {
    for args in [quote!(), quote!(pub), quote!(pub trait)] {
        assert!(error(args, quote!(impl String {})).contains("requires a trait name"));
    }
    for args in [
        quote!(TextExt, Another),
        quote!(TextExt<T>),
        quote!(name = TextExt),
    ] {
        assert!(error(args, quote!(impl String {})).contains("one trait name without arguments"));
    }
}

#[test]
fn unsupported_group_items_are_rejected_before_emission() {
    for (input, expected) in [
        (
            quote!(
                struct Item;
            ),
            "expects an inherent-style impl",
        ),
        (
            quote!(impl Clone for Item { fn clone(&self) -> Self { todo!() } }),
            "safe inherent-style impl",
        ),
        (
            quote!(
                unsafe impl Item {
                    fn value(&self) {}
                }
            ),
            "safe inherent-style impl",
        ),
        (
            quote!(default impl Item { fn value(&self) {} }),
            "safe inherent-style impl",
        ),
        (quote!(impl Item {}), "at least one"),
        (
            quote!(impl Item { const VALUE: u8 = 1; }),
            "only ordinary methods",
        ),
        (
            quote!(impl Item { type Value = u8; }),
            "only ordinary methods",
        ),
        (
            quote!(impl Item { make_methods!(); }),
            "only ordinary methods",
        ),
        (
            quote!(impl Item { fn value(&self) {} fn value(&self) {} }),
            "distinct names",
        ),
    ] {
        let actual = error(quote!(ItemExt), input);
        assert!(actual.contains(expected), "{actual}");
    }
}

#[test]
fn method_visibility_and_unsupported_function_qualifiers_are_explicit_errors() {
    for input in [
        quote!(impl Item { pub fn value(&self) {} }),
        quote!(impl Item { pub(crate) fn value(&self) {} }),
    ] {
        assert!(error(quote!(ItemExt), input).contains("inherit the trait visibility"));
    }
    for method in [
        quote!(
            const fn value(&self) {}
        ),
        quote!(
            unsafe fn value(&self) {}
        ),
        quote!(
            extern "C" fn value(&self) {}
        ),
        quote!(
            unsafe extern "C" fn value(first: u8, ...) {}
        ),
        quote!(default fn value(&self) {}),
    ] {
        let actual = error(quote!(ItemExt), quote!(impl Item { #method }));
        assert!(actual.contains("safe non-const"), "{actual}");
    }
}

#[test]
fn typed_receivers_and_nonbinding_argument_patterns_are_rejected() {
    for method in [
        quote!(
            fn value(self: &Self) {}
        ),
        quote!(
            fn value(self: Box<Self>) {}
        ),
    ] {
        assert!(error(quote!(ItemExt), quote!(impl Item { #method })).contains("ordinary self"));
    }
    for method in [
        quote!(
            fn value(&self, _: u8) {}
        ),
        quote!(
            fn value(&self, (a, b): (u8, u8)) {}
        ),
        quote!(
            fn value(&self, ref a: u8) {}
        ),
        quote!(
            fn value(&self, a @ Some(_): Option<u8>) {}
        ),
    ] {
        assert!(
            error(quote!(ItemExt), quote!(impl Item { #method })).contains("simple named bindings")
        );
    }
}

#[test]
fn precise_captures_and_unresolved_signature_types_are_rejected() {
    for (method, expected) in [
        (
            quote!(
                fn value(&self) -> impl Copy + use<> {
                    1u8
                }
            ),
            "extension outputs do not support precise capture bounds",
        ),
        (
            quote!(
                fn value(&self) -> Option<impl Copy + use<>> {
                    Some(1u8)
                }
            ),
            "extension outputs do not support precise capture bounds",
        ),
        (
            quote!(
                fn value(&self) -> _ {
                    1u8
                }
            ),
            "explicit types",
        ),
        (
            quote!(
                fn value(&self, value: selected!()) {}
            ),
            "do not support type macros",
        ),
        (
            quote!(
                fn value(&self) -> selected!() {}
            ),
            "do not support type macros",
        ),
    ] {
        let actual = error(quote!(ItemExt), quote!(impl Item { #method }));
        assert!(actual.contains(expected), "{actual}");
    }
    assert!(
        error(quote!(ItemExt), quote!(impl Self { fn value(&self) {} }))
            .contains("owner cannot refer to Self")
    );
    assert!(error(
        quote!(ItemExt),
        quote!(impl selected!() { fn value(&self) {} })
    )
    .contains("do not support type macros"));
}

#[test]
fn generic_defaults_and_generated_trait_name_shadowing_are_rejected() {
    for input in [
        quote!(
            impl<T = u8> Vec<T> {
                fn value(&self) {}
            }
        ),
        quote!(
            impl<const N: usize = 2> [u8; N] {
                fn value(&self) {}
            }
        ),
        quote!(impl Item { fn value<T = u8>(&self) {} }),
    ] {
        assert!(error(quote!(ItemExt), input).contains("generic parameters cannot have defaults"));
    }
    assert!(error(
        quote!(T),
        quote!(
            impl<T> Vec<T> {
                fn value(&self) {}
            }
        )
    )
    .contains("trait name must differ"));
    assert!(error(
        quote!(r#type),
        quote!(
            impl<r#type> Vec<r#type> {
                fn value(&self) {}
            }
        )
    )
    .contains("trait name must differ"));
}

#[test]
fn remaining_conditionals_and_lint_expectations_are_not_duplicated() {
    for input in [
        quote!(
            #[cfg(feature = "a")]
            impl Item {
                fn value(&self) {}
            }
        ),
        quote!(
            impl<#[cfg(feature = "a")] T> Vec<T> {
                fn value(&self) {}
            }
        ),
        quote!(impl Item { #[cfg(feature = "a")] fn value(&self) {} }),
        quote!(impl Item { fn value<#[cfg_attr(feature = "a", allow(unused))] T>(&self) {} }),
        quote!(impl Item { fn value(&self, #[cfg(feature = "a")] input: u8) {} }),
    ] {
        assert!(error(quote!(ItemExt), input).contains("remaining cfg or cfg_attr"));
    }
    assert!(error(
        quote!(ItemExt),
        quote!(impl Item { #[expect(unused)] fn value(&self) {} })
    )
    .contains("does not duplicate #[expect]"));
}

#[test]
fn unreviewed_attributes_and_group_deprecation_are_rejected() {
    for input in [
        quote!(
            #[deprecated]
            impl Item {
                fn value(&self) {}
            }
        ),
        quote!(
            #[must_use]
            impl Item {
                fn value(&self) {}
            }
        ),
        quote!(impl Item { #[another::macro_attribute] fn value(&self) {} }),
        quote!(impl Item { fn value(&self, #[some_attribute] input: u8) {} }),
    ] {
        assert!(error(quote!(ItemExt), input).contains("unsupported extension attribute"));
    }
}
