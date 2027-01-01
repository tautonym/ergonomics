use super::*;

#[test]
fn preserves_original_constructor_and_forwards_selected_attributes() {
    let original: ItemImpl = parse_quote! {
        impl<T> crate::model::Store<Vec<T>> {
            /// Creates a validated store.
            #[builder]
            #[track_caller]
            #[must_use = "handle this store"]
            pub(crate) fn new(#[builder(default)] mut values: Vec<T>) -> Self
            where T: Clone {
                values.clear();
                Self { values }
            }
        }
    };
    let tokens = expand(TokenStream::new(), quote!(#original)).unwrap();
    let expanded: syn::File = syn::parse2(tokens).unwrap();
    let syn::Item::Impl(preserved) = &expanded.items[0] else {
        panic!("the original impl is emitted first");
    };
    let ImplItem::Fn(source) = &original.items[0] else {
        unreachable!();
    };
    let ImplItem::Fn(actual) = &preserved.items[0] else {
        unreachable!();
    };
    let mut expected_signature = source.sig.clone();
    for argument in &mut expected_signature.inputs {
        if let FnArg::Typed(argument) = argument {
            argument
                .attrs
                .retain(|attribute| !attribute.path().is_ident("builder"));
        }
    }
    assert_eq!(actual.sig, expected_signature);
    assert_eq!(actual.vis, source.vis);
    assert_eq!(actual.block, source.block);
    let methods = expanded
        .items
        .iter()
        .filter_map(|item| match item {
            syn::Item::Impl(implementation) => Some(implementation),
            _ => None,
        })
        .flat_map(|implementation| implementation.items.iter())
        .filter_map(|item| match item {
            ImplItem::Fn(method) => Some(method),
            _ => None,
        })
        .collect::<Vec<_>>();
    let build = methods
        .iter()
        .find(|method| method.sig.ident == "build")
        .unwrap();
    assert!(build
        .attrs
        .iter()
        .any(|attribute| attribute.path().is_ident("track_caller")));
    assert_eq!(
        build
            .attrs
            .iter()
            .filter(|attribute| attribute.path().is_ident("must_use"))
            .count(),
        1
    );
    assert!(build
        .attrs
        .iter()
        .any(|attribute| quote!(#attribute).to_string().contains("handle this store")));
    let entry = methods
        .iter()
        .find(|method| method.sig.ident == "builder")
        .unwrap();
    assert!(entry.attrs.iter().any(|attribute| quote!(#attribute)
        .to_string()
        .contains("Creates a validated store.")));
}
