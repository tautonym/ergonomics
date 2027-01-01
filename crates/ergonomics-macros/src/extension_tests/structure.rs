use super::*;
use syn::parse_quote;

#[test]
fn a_group_creates_one_named_trait_and_matching_foreign_implementation() {
    let (declaration, implementation) = expanded(
        quote!(pub(crate) TextExt),
        quote! {
            impl String {
                fn present(&self) -> bool { !self.is_empty() }
                fn take(self) -> Self { self }
            }
        },
    );
    assert_eq!(declaration.ident, "TextExt");
    assert_eq!(declaration.vis, parse_quote!(pub(crate)));
    assert_eq!(declaration.items.len(), 2);
    assert!(declaration.supertraits.is_empty());
    assert_eq!(text(&implementation.self_ty), "String");
    let (negation, path, _) = implementation.trait_.unwrap();
    assert!(negation.is_none());
    assert_eq!(text(&path), "TextExt");
}

#[test]
fn original_signatures_and_bodies_remain_in_the_only_implementation() {
    let original: ItemImpl = parse_quote! {
        impl Vec<u8> {
            fn total(&self) -> usize { self.len() }
            fn append_all(&mut self, mut incoming: Vec<u8>) { self.append(&mut incoming); }
            fn finish(mut self) -> Self { self.push(7); self }
            fn empty() -> Self { Vec::new() }
        }
    };
    let (_, implementation) = expanded(quote!(VecExt), quote!(#original));
    assert_eq!(implementation.items, original.items);
    assert_eq!(implementation.self_ty, original.self_ty);
    assert_eq!(implementation.generics, original.generics);
}

#[test]
fn impl_generics_and_where_clauses_are_mirrored_without_inferred_bounds() {
    let original: ItemImpl = parse_quote! {
        impl<'a, T: ?Sized, const N: usize> [&'a T; N]
        where
            T: core::fmt::Debug,
        {
            fn width<U>(&self, value: U) -> (usize, U) where U: Copy { (N, value) }
        }
    };
    let (declaration, implementation) = expanded(quote!(pub ArrayExt), quote!(#original));
    assert_eq!(declaration.generics, original.generics);
    assert_eq!(implementation.generics, original.generics);
    assert!(declaration.supertraits.is_empty());
    assert_eq!(
        text(&implementation.trait_.unwrap().1),
        "ArrayExt < 'a , T , { N } >"
    );
    assert_eq!(
        declaration_method(&declaration, 0).sig,
        implementation_method(&original, 0).sig
    );
}

#[test]
fn self_bounds_remain_method_local_and_authored() {
    let original: ItemImpl = parse_quote! {
        impl<T: ?Sized> T {
            fn view(&self) -> &Self { self }
            fn wrap(self) -> Option<Self> where Self: Sized { Some(self) }
        }
    };
    let (declaration, implementation) = expanded(quote!(pub ValueExt), quote!(#original));
    assert!(declaration.supertraits.is_empty());
    assert!(declaration.generics.where_clause.is_none());
    for index in 0..2 {
        assert_eq!(
            declaration_method(&declaration, index).sig,
            implementation_method(&original, index).sig
        );
    }
    assert_eq!(implementation.items, original.items);
}

#[test]
fn borrowed_lifetimes_are_not_rewritten() {
    let original: ItemImpl = parse_quote! {
        impl<'payload> [Delivery<'payload>] {
            fn choose<'batch>(&'batch self, name: &str) -> Option<&'batch Delivery<'payload>>
            where 'payload: 'batch {
                self.iter().find(|delivery| delivery.name == name)
            }
        }
    };
    let (declaration, implementation) = expanded(quote!(pub DeliveryExt), quote!(#original));
    assert_eq!(
        declaration_method(&declaration, 0).sig,
        implementation_method(&original, 0).sig
    );
    assert_eq!(implementation.items, original.items);
}

#[test]
fn raw_names_and_all_rust_trait_visibilities_remain_explicit() {
    for visibility in [
        quote!(),
        quote!(pub),
        quote!(pub(super)),
        quote!(pub(in crate::domain)),
    ] {
        let (declaration, implementation) = expanded(
            quote!(#visibility r#type),
            quote!(impl str { fn r#match(&self) -> bool { self.is_empty() } }),
        );
        assert_eq!(text(&declaration.vis), text(&visibility));
        assert_eq!(text(&declaration.ident), "r#type");
        assert_eq!(text(&implementation.trait_.unwrap().1), "r#type");
        assert_eq!(
            text(&declaration_method(&declaration, 0).sig.ident),
            "r#match"
        );
    }
}

#[test]
fn unsized_reference_array_and_blanket_targets_keep_their_written_owner() {
    for input in [
        quote!(impl str { fn size(&self) -> usize { self.len() } }),
        quote!(
            impl<T> [T] {
                fn size(&self) -> usize {
                    self.len()
                }
            }
        ),
        quote!(
            impl<T, const N: usize> [T; N] {
                fn size(&self) -> usize {
                    N
                }
            }
        ),
        quote!(
            impl<'a, T: ?Sized> &'a T {
                fn inner(self) -> &'a T {
                    self
                }
            }
        ),
        quote!(
            impl<T: ?Sized> T {
                fn identity(&self) -> &Self {
                    self
                }
            }
        ),
    ] {
        let original: ItemImpl = syn::parse2(input.clone()).unwrap();
        let (declaration, implementation) = expanded(quote!(pub Helpers), input);
        assert_eq!(implementation.self_ty, original.self_ty);
        assert!(declaration.supertraits.is_empty());
    }
}

#[test]
fn argument_impl_trait_and_named_method_generics_remain_ordinary_signatures() {
    let original: ItemImpl = parse_quote! {
        impl String {
            fn select<T: Default, const N: usize>(&self, value: impl AsRef<str>) -> [T; N] {
                let _ = value.as_ref();
                core::array::from_fn(|_| T::default())
            }
        }
    };
    let (declaration, implementation) = expanded(quote!(TextExt), quote!(#original));
    assert_eq!(
        declaration_method(&declaration, 0).sig,
        implementation_method(&original, 0).sig
    );
    assert_eq!(implementation.items, original.items);
}

#[test]
fn nested_items_and_macro_inputs_inside_the_body_are_not_traversed() {
    let original: ItemImpl = parse_quote! {
        impl String {
            fn inspect(&self) -> usize {
                struct Local;
                impl Local { fn new() -> Self { Self } }
                let _ = Local::new();
                body_macro!(Self, self);
                core::mem::size_of::<Self>()
            }
        }
    };
    let (_, implementation) = expanded(quote!(InspectExt), quote!(#original));
    assert_eq!(implementation.items, original.items);
}
