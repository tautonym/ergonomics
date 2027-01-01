use super::*;

fn attribute_names(attributes: &[syn::Attribute]) -> Vec<String> {
    attributes
        .iter()
        .map(|attribute| text(attribute.path()))
        .collect()
}

#[test]
fn async_contract_and_code_attributes_follow_the_existing_routes() {
    let (declaration, implementation) = expanded(
        quote!(pub TextExt),
        quote! {
            /// Async text operations.
            #[forbid(async_fn_in_trait)]
            impl str {
                /// Read after waiting.
                #[must_use = "await the operation"]
                #[deprecated(note = "use read instead")]
                #[inline]
                #[cold]
                #[deny(unused_variables)]
                async fn old(&self) -> &str {
                    core::future::ready(()).await;
                    self
                }
            }
        },
    );
    assert_eq!(attribute_names(&declaration.attrs), ["doc", "forbid"]);
    assert_eq!(attribute_names(&implementation.attrs), ["forbid"]);
    assert_eq!(
        attribute_names(&declaration_method(&declaration, 0).attrs),
        ["doc", "must_use", "deprecated", "deny"]
    );
    assert_eq!(
        attribute_names(&implementation_method(&implementation, 0).attrs),
        ["inline", "cold", "deny"]
    );
    assert!(!text(&declaration).contains("allow"));
    assert!(!text(&implementation).contains("allow"));
}

#[test]
fn sync_track_caller_stays_available_in_a_mixed_group() {
    let (declaration, implementation) = expanded(
        quote!(ItemExt),
        quote! {
            impl Item {
                #[track_caller]
                fn caller(&self) -> &'static core::panic::Location<'static> {
                    core::panic::Location::caller()
                }

                async fn wait(&self) { core::future::ready(()).await; }
            }
        },
    );
    assert_eq!(
        attribute_names(&declaration_method(&declaration, 0).attrs),
        ["track_caller"]
    );
    assert_eq!(
        attribute_names(&implementation_method(&implementation, 0).attrs),
        ["track_caller"]
    );
    assert!(declaration_method(&declaration, 1).attrs.is_empty());
    assert!(implementation_method(&implementation, 1).attrs.is_empty());
}

#[test]
fn async_parameters_keep_authored_attributes_without_generated_lint_policy() {
    let original: ItemImpl = ::syn::parse_quote! {
        impl String {
            async fn update<#[allow(unused)] T>(
                #[allow(unused)] &mut self,
                #[allow(unused)] mut value: T,
            ) {
                core::future::ready(()).await;
                let _ = &mut value;
            }
        }
    };
    let (declaration, implementation) = expanded(quote!(TextExt), quote!(#original));
    let required = declaration_method(&declaration, 0);
    let authored = implementation_method(&original, 0);
    assert_eq!(required.sig.generics, authored.sig.generics);
    let syn::FnArg::Typed(parameter) = &required.sig.inputs[1] else {
        panic!()
    };
    assert_eq!(attribute_names(&parameter.attrs), ["allow"]);
    let syn::Pat::Ident(binding) = parameter.pat.as_ref() else {
        panic!()
    };
    assert!(binding.mutability.is_none());
    assert!(required.attrs.is_empty());
    assert!(declaration.attrs.is_empty());
    assert!(implementation.attrs.is_empty());
    assert_eq!(implementation.items, original.items);
}
