use super::{generic_support::*, *};

#[test]
fn original_generic_constructor_signature_and_body_remain_authored() {
    let original: ItemImpl = parse_quote! {
        impl<T> crate::Store<T> {
            /// Performs the authored conversion.
            #[builder]
            #[track_caller]
            #[must_use = "handle construction"]
            pub(crate) fn new<'a, U: Into<T>, const N: usize>(
                input: U,
                #[builder(default)] mut values: Vec<&'a str>,
            ) -> Self where U: Clone {
                values.clear();
                todo!()
            }
        }
    };
    let file = generated(quote!(#original));
    let syn::Item::Impl(preserved) = &file.items[0] else {
        panic!("original impl first")
    };
    let ImplItem::Fn(before) = &original.items[0] else {
        unreachable!()
    };
    let ImplItem::Fn(after) = &preserved.items[0] else {
        unreachable!()
    };
    let mut expected = before.sig.clone();
    for argument in &mut expected.inputs {
        if let FnArg::Typed(input) = argument {
            input
                .attrs
                .retain(|attribute| !attribute.path().is_ident("builder"));
        }
    }
    assert_eq!(after.sig, expected);
    assert_eq!(after.block, before.block);
    assert_eq!(after.vis, before.vis);
    assert!(text(&entry(&file).1.attrs[1]).contains("authored conversion"));
    assert!(text(&file).contains("handle construction"));
}

#[test]
fn both_where_clauses_and_inline_bounds_reach_the_builder_schema() {
    let file = generated(quote! {
        impl<'owner, T: ?Sized> Store<&'owner T> where T: 'owner {
            #[builder]
            fn new<'input, U: ?Sized>(input: &'input U) -> Self
            where 'input: 'owner, U: View<T>, Self: Copy {
                todo!()
            }
        }
    });
    let schema = text(&schema(&file).generics);
    assert!(schema.contains("T : ? Sized"));
    assert!(schema.contains("U : ? Sized"));
    let (_, method) = entry(&file);
    let clause = text(&method.sig.generics.where_clause);
    for expected in [
        "T : 'owner",
        "'input : 'owner",
        "U : View < T >",
        ":: core :: marker :: Sized",
    ] {
        assert!(clause.contains(expected), "{clause}");
    }
    assert!(clause.contains(&text(quote!(Store::<&'owner T> : Copy))));
}

#[test]
fn method_defaults_keep_owner_self_and_generic_type_identities() {
    let file = generated(quote! {
        impl<T> Store<T> {
            #[builder]
            fn new<U: Default>(#[builder(default = Self::input::<U>())] value: U) -> Self {
                todo!()
            }
        }
    });
    assert!(text(&file).contains(&text(quote!(Store::<T>::input::<U>()))));
    let expected: syn::ExprPath = parse_quote!(<Store<T>>::new::<U>);
    assert!(text(&file).contains(&text(expected)));
}

#[test]
fn generated_helper_names_remain_hygienic_against_method_parameters() {
    let file = generated(quote! {
        impl Store {
            #[builder]
            fn new<__ErgonomicsState, __ergonomics_builder_Store>(
                input: __ErgonomicsState,
                second: __ergonomics_builder_Store,
            ) -> Self { todo!() }
        }
    });
    let output = text(&file);
    assert!(output.contains("mod __ergonomics_builder_Store_"));
    assert_eq!(
        parameters(&schema(&file).generics).last().unwrap(),
        "__ErgonomicsState_"
    );
}

#[test]
fn generated_entry_places_inline_bounds_with_its_inferred_requirements() {
    let file = generated(quote! {
        impl<'a, T> Store<'a, T> {
            #[builder]
            fn new<'b: 'a, U: ?Sized + AsRef<T>>(value: &'b U) -> Self { todo!() }
        }
    });
    let (_, method) = entry(&file);
    for parameter in &method.sig.generics.params {
        match parameter {
            GenericParam::Type(value) => assert!(value.bounds.is_empty()),
            GenericParam::Lifetime(value) => assert!(value.bounds.is_empty()),
            GenericParam::Const(_) => {}
        }
    }
    let clause = text(&method.sig.generics.where_clause);
    assert!(clause.contains("'b : 'a"));
    assert!(clause.contains("U : ? Sized + AsRef < T >"));
}
