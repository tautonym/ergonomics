use super::*;
use syn::parse_quote;

#[test]
fn async_group_emits_one_required_future_signature_and_the_original_native_body() {
    let original: ItemImpl = parse_quote! {
        impl String {
            fn count(&self) -> usize { self.len() }

            async fn checked<'call>(&'call self, expected: &str) -> Result<&'call str, usize> {
                core::future::ready(()).await;
                if self == expected { return Ok(self.as_str()); }
                Err(self.len())
            }
        }
    };
    let (declaration, implementation) = expanded(quote!(pub TextExt), quote!(#original));
    assert_eq!(declaration.items.len(), 2);
    assert_eq!(implementation.items, original.items);
    assert_eq!(
        declaration_method(&declaration, 0).sig,
        implementation_method(&original, 0).sig
    );
    let required = declaration_method(&declaration, 1);
    assert!(required.sig.asyncness.is_none());
    assert_eq!(
        required.sig,
        parse_quote!(
            fn checked<'call>(&'call self, expected: &str)
                -> impl ::core::future::Future<Output = Result<&'call str, usize>>
        )
    );
    assert!(implementation_method(&implementation, 1)
        .sig
        .asyncness
        .is_some());
    assert!(declaration.supertraits.is_empty());
}

#[test]
fn implicit_unit_output_becomes_an_explicit_future_of_unit() {
    let original: ItemImpl = parse_quote! {
        impl Item {
            async fn changed(&mut self) { self.tick().await; }
            async fn explicit(&self) -> () { self.wait().await; }
        }
    };
    let (declaration, implementation) = expanded(quote!(ItemExt), quote!(#original));
    for index in 0..2 {
        let required = declaration_method(&declaration, index);
        assert_eq!(
            required.sig.output,
            parse_quote!(-> impl ::core::future::Future<Output = ()>)
        );
        assert!(required.sig.generics.where_clause.is_none());
        assert!(required.attrs.is_empty());
    }
    assert_eq!(implementation.items, original.items);
    assert!(declaration.attrs.is_empty());
    assert!(implementation.attrs.is_empty());
}

#[test]
fn owner_and_method_generics_are_preserved_without_inferred_future_bounds() {
    let original: ItemImpl = parse_quote! {
        impl<'data, T: ?Sized + 'data, const N: usize> Holder<'data, T, N> {
            async fn tagged<'call, U, const M: usize>(
                &'call self,
                value: U,
                tag: &'call str,
            ) -> (&'data T, U, &'call str, [u8; M])
            where
                U: 'call,
            {
                self.wait().await;
                (self.value, value, tag, [0; M])
            }
        }
    };
    let (declaration, implementation) = expanded(quote!(pub HolderExt), quote!(#original));
    let required = declaration_method(&declaration, 0);
    let authored = implementation_method(&original, 0);
    assert_eq!(declaration.generics, original.generics);
    assert_eq!(implementation.generics, original.generics);
    assert_eq!(implementation.self_ty, original.self_ty);
    assert_eq!(required.sig.generics, authored.sig.generics);
    assert_eq!(required.sig.inputs, authored.sig.inputs);
    assert_eq!(
        required.sig.output,
        parse_quote!(-> impl ::core::future::Future<Output = (&'data T, U, &'call str, [u8; M])>)
    );
    assert_eq!(
        implementation.trait_.as_ref().unwrap().1,
        parse_quote!(HolderExt<'data, T, { N }>)
    );
    assert_eq!(implementation.items, original.items);
    assert!(declaration.supertraits.is_empty());
}

#[test]
fn mutable_owned_bindings_are_removed_only_from_the_required_signature() {
    let original: ItemImpl = parse_quote! {
        impl Vec<u8> {
            async fn finish(mut self, mut value: u8) -> Self
            where
                Self: Sized,
            {
                value += 1;
                core::future::ready(()).await;
                self.push(value);
                self
            }
        }
    };
    let (declaration, implementation) = expanded(quote!(VecExt), quote!(#original));
    assert_eq!(
        declaration_method(&declaration, 0).sig,
        parse_quote!(
            fn finish(self, value: u8) -> impl ::core::future::Future<Output = Self>
            where
                Self: Sized,
        )
    );
    assert_eq!(implementation.items, original.items);
}

#[test]
fn async_associated_functions_and_argument_impl_trait_keep_their_authored_contracts() {
    let original: ItemImpl = parse_quote! {
        impl<T> Vec<T> {
            async fn from_value(value: T) -> Self where Self: Sized {
                core::future::ready(()).await;
                vec![value]
            }

            async fn converted<U>(self, convert: impl FnMut(T) -> U) -> Vec<U> {
                core::future::ready(()).await;
                self.into_iter().map(convert).collect()
            }
        }
    };
    let (declaration, implementation) = expanded(quote!(VecExt), quote!(#original));
    for index in 0..2 {
        let required = declaration_method(&declaration, index);
        let authored = implementation_method(&original, index);
        assert_eq!(required.sig.inputs, authored.sig.inputs);
        assert_eq!(required.sig.generics, authored.sig.generics);
    }
    assert_eq!(
        declaration_method(&declaration, 0).sig.output,
        parse_quote!(-> impl ::core::future::Future<Output = Self>)
    );
    assert_eq!(
        declaration_method(&declaration, 1).sig.output,
        parse_quote!(-> impl ::core::future::Future<Output = Vec<U>>)
    );
    assert_eq!(implementation.items, original.items);
}
