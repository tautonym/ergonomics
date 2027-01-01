use super::*;
use syn::parse_quote;

fn attribute_names(attributes: &[syn::Attribute]) -> Vec<String> {
    attributes
        .iter()
        .map(|attribute| text(attribute.path()))
        .collect()
}

#[test]
fn group_documentation_is_public_and_lint_policy_applies_to_both_items() {
    let (declaration, implementation) = expanded(
        quote!(pub TextExt),
        quote! {
            /// Text conveniences.
            #[doc(alias = "text_operations")]
            #[deny(unused_variables)]
            impl str { fn present(&self) -> bool { !self.is_empty() } }
        },
    );
    assert_eq!(attribute_names(&declaration.attrs), ["doc", "doc", "deny"]);
    assert_eq!(attribute_names(&implementation.attrs), ["deny"]);
}

#[test]
fn contract_and_code_attributes_are_routed_without_a_generated_allowance() {
    let (declaration, implementation) = expanded(
        quote!(pub TextExt),
        quote! {
            impl str {
                /// Inspect a string.
                #[must_use = "inspect the result"]
                #[deprecated(note = "use present instead")]
                #[track_caller]
                #[inline(always)]
                #[cold]
                #[forbid(deprecated)]
                fn old(&self) -> bool { !self.is_empty() }
            }
        },
    );
    assert_eq!(
        attribute_names(&declaration_method(&declaration, 0).attrs),
        ["doc", "must_use", "deprecated", "track_caller", "forbid"]
    );
    assert_eq!(
        attribute_names(&implementation_method(&implementation, 0).attrs),
        ["track_caller", "inline", "cold", "forbid"]
    );
    assert!(!text(&implementation).contains("allow"));
}

#[test]
fn parameter_lint_attributes_remain_on_both_signatures() {
    let original: ItemImpl = parse_quote! {
        impl String {
            fn extend<#[allow(unused)] T>(
                #[allow(unused)] &mut self,
                #[allow(unused)] mut value: T,
            ) {
                let _ = &mut value;
            }
        }
    };
    let (declaration, implementation) = expanded(quote!(TextExt), quote!(#original));
    let signature = &declaration_method(&declaration, 0).sig;
    assert_eq!(
        signature.generics,
        implementation_method(&original, 0).sig.generics
    );
    assert_eq!(implementation.items, original.items);
    let syn::FnArg::Receiver(receiver) = &signature.inputs[0] else {
        panic!()
    };
    assert_eq!(attribute_names(&receiver.attrs), ["allow"]);
    assert!(receiver.mutability.is_some());
    let syn::FnArg::Typed(parameter) = &signature.inputs[1] else {
        panic!()
    };
    assert_eq!(attribute_names(&parameter.attrs), ["allow"]);
    let syn::Pat::Ident(binding) = parameter.pat.as_ref() else {
        panic!()
    };
    assert!(binding.mutability.is_none());
}

#[test]
fn by_value_mut_self_is_only_removed_from_the_trait_prototype() {
    let original: ItemImpl = parse_quote! {
        impl Vec<u8> { fn finish(mut self) -> Self { self.push(1); self } }
    };
    let (declaration, implementation) = expanded(quote!(VecExt), quote!(#original));
    let syn::FnArg::Receiver(receiver) = &declaration_method(&declaration, 0).sig.inputs[0] else {
        panic!("expected receiver");
    };
    assert!(receiver.reference.is_none());
    assert!(receiver.mutability.is_none());
    assert_eq!(implementation.items, original.items);
}
