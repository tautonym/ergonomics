use super::*;

#[test]
fn async_track_caller_is_rejected_as_ineffective() {
    let actual = error(
        quote!(ItemExt),
        quote!(impl Item { #[track_caller] async fn changed(&self) {} }),
    );
    assert_eq!(
        actual,
        "extension does not support track_caller on async functions; caller tracking is ineffective for native async functions"
    );
}

#[test]
fn async_does_not_make_other_unsupported_qualifiers_valid() {
    for method in [
        quote!(
            async unsafe fn changed(&self) {}
        ),
        quote!(
            async extern "C" fn changed(&self) {}
        ),
        quote!(default async fn changed(&self) {}),
    ] {
        let actual = error(quote!(ItemExt), quote!(impl Item { #method }));
        assert!(actual.contains("safe non-const Rust functions"), "{actual}");
    }
}

#[test]
fn async_result_types_are_validated_before_wrapping_them_in_a_future() {
    for (method, expected) in [
        (
            quote!(
                async fn changed(&self) -> impl Copy + use<> {
                    1_u8
                }
            ),
            "extension outputs do not support precise capture bounds",
        ),
        (
            quote!(
                async fn changed(&self) -> Option<impl Copy + use<>> {
                    Some(1_u8)
                }
            ),
            "extension outputs do not support precise capture bounds",
        ),
        (
            quote!(
                async fn changed(&self) -> _ {
                    1_u8
                }
            ),
            "replace _ with a named type",
        ),
        (
            quote!(
                async fn changed(&self) -> selected!() {
                    todo!()
                }
            ),
            "do not support type macros",
        ),
    ] {
        let actual = error(quote!(ItemExt), quote!(impl Item { #method }));
        assert!(actual.contains(expected), "{actual}");
    }
}

#[test]
fn async_functions_still_require_ordinary_receivers_named_bindings_and_inherited_visibility() {
    for (method, expected) in [
        (
            quote!(
                pub async fn changed(&self) {}
            ),
            "inherit the trait visibility",
        ),
        (
            quote!(
                async fn changed(self: Box<Self>) {}
            ),
            "ordinary self",
        ),
        (
            quote!(
                async fn changed(&self, (left, right): (u8, u8)) {}
            ),
            "simple named bindings",
        ),
    ] {
        let actual = error(quote!(ItemExt), quote!(impl Item { #method }));
        assert!(actual.contains(expected), "{actual}");
    }
}

#[test]
fn async_never_outputs_have_an_explicit_msrv_boundary_even_through_type_groups() {
    let grouped = proc_macro2::Group::new(proc_macro2::Delimiter::None, quote!(!));
    for output in [quote!(!), quote!((!)), quote!(#grouped), quote!((#grouped))] {
        let actual = error(
            quote!(ItemExt),
            quote!(impl Item { async fn stopped(&self) -> #output { loop {} } }),
        );
        assert_eq!(
            actual,
            "async extension functions cannot return the never type on Rust 1.88; use an explicit output type for the generated Future contract"
        );
    }
}

#[test]
fn sync_never_outputs_retain_their_existing_native_signature_and_body() {
    let original: ItemImpl = ::syn::parse_quote! {
        impl Item {
            fn stopped(&self) -> ! { panic!("stopped") }
        }
    };
    let (declaration, implementation) = expanded(quote!(ItemExt), quote!(#original));
    assert_eq!(
        declaration_method(&declaration, 0).sig,
        implementation_method(&original, 0).sig
    );
    assert_eq!(implementation.items, original.items);
}
