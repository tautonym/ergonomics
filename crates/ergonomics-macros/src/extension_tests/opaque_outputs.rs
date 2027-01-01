use super::*;

#[test]
fn sync_opaque_declarations_and_implementation_bodies_are_copied_exactly() {
    let original: ItemImpl = ::syn::parse_quote! {
        impl<'data, T: 'data, const N: usize> Store<'data, T, N> {
            #[must_use]
            fn selected<'view>(&'view self) -> impl DoubleEndedIterator<Item = &'view T> + 'view
            where 'data: 'view {
                self.values.iter().filter(|_| true)
            }
            fn summary(&self) -> Result<impl Iterator<Item = impl Copy>, Error> {
                Ok([1u8, 2u8].into_iter())
            }
        }
    };
    let (declaration, implementation) = expanded(quote!(pub StoreExt), quote!(#original));
    assert_eq!(declaration.generics, original.generics);
    for index in 0..original.items.len() {
        let required = declaration_method(&declaration, index);
        let authored = implementation_method(&original, index);
        let generated = implementation_method(&implementation, index);
        assert_eq!(required.sig, authored.sig);
        assert_eq!(required.attrs, authored.attrs);
        assert_eq!(generated.sig, authored.sig);
        assert_eq!(generated.block, authored.block);
        assert!(generated.attrs.is_empty());
    }
}

#[test]
fn written_future_capabilities_remain_on_the_required_trait_contract() {
    let original: ItemImpl = ::syn::parse_quote! {
        impl Record {
            fn read(&self) -> impl ::core::future::Future<Output = u8> + Send + '_ {
                async move { self.value }
            }
        }
    };
    let (declaration, implementation) = expanded(quote!(pub RecordExt), quote!(#original));
    assert_eq!(implementation.items, original.items);
    assert_eq!(
        declaration_method(&declaration, 0).sig,
        implementation_method(&original, 0).sig
    );
}

#[test]
fn async_payloads_remain_opaque_inside_the_required_future_output() {
    let original: ItemImpl = ::syn::parse_quote! {
        impl Record {
            async fn selected(&self) -> Result<impl Iterator<Item = impl Copy> + '_, Error> {
                Ok(self.values.iter())
            }
        }
    };
    let (declaration, implementation) = expanded(quote!(RecordExt), quote!(#original));
    assert_eq!(implementation.items, original.items);
    let required = declaration_method(&declaration, 0);
    let authored = implementation_method(&original, 0);
    assert!(required.sig.asyncness.is_none());
    let syn::ReturnType::Type(_, output) = &authored.sig.output else {
        panic!("authored output");
    };
    let expected: syn::ReturnType =
        ::syn::parse_quote!(-> impl ::core::future::Future<Output = #output>);
    assert_eq!(required.sig.output, expected);
}

#[test]
fn nested_precise_captures_receive_the_explicit_policy_error() {
    for output in [
        quote!(impl Iterator<Item = u8> + use<>),
        quote!(Result<impl Iterator<Item = impl Copy + use<>>, Error>),
        quote!(impl core::future::Future<Output = impl Copy + use<>>),
    ] {
        for execution in [quote!(), quote!(async)] {
            let actual = error(
                quote!(RecordExt),
                quote!(impl Record { #execution fn value(&self) -> #output { todo!() } }),
            );
            assert!(
                actual.contains("extension outputs do not support precise capture bounds"),
                "{actual}"
            );
        }
    }
}

#[test]
fn opaque_outputs_still_validate_visible_nested_types() {
    for (output, expected) in [
        (
            quote!(impl Iterator<Item = _>),
            "replace _ with a named type",
        ),
        (
            quote!(impl Iterator<Item = value!()>),
            "do not support type macros",
        ),
    ] {
        let actual = error(
            quote!(RecordExt),
            quote!(impl Record { fn value(&self) -> #output { todo!() } }),
        );
        assert!(actual.contains(expected), "{actual}");
    }
}
