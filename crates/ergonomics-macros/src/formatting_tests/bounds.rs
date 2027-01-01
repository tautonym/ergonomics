use super::*;

#[test]
fn only_actual_referenced_field_types_receive_bounds() {
    let expanded = expansion("#[display(\"{marker:?} {value:x} {value}\")] struct Value<T, U> { marker: PhantomData<T>, value: U, unused: T }").unwrap();
    let implementation: syn::ItemImpl = syn::parse2(expanded).unwrap();
    let predicates = implementation.generics.where_clause.unwrap().predicates;
    assert_eq!(predicates.len(), 3);
    let rendered = ::quote::quote!(#predicates).to_string();
    assert!(rendered.contains("PhantomData < T > : :: core :: fmt :: Debug"));
    assert!(rendered.contains("U : :: core :: fmt :: LowerHex"));
    assert!(rendered.contains("U : :: core :: fmt :: Display"));
    assert!(!rendered.contains("T :"));
}

#[test]
fn recursive_display_bounds_do_not_create_trait_cycles() {
    for source in [
        "enum Chain { #[display(\"end\")] End, #[display(\"{0}\")] Next(Box<Self>) }",
        "enum Chain { #[display(\"end\")] End, #[display(\"{0}\")] Next(Box<Chain>) }",
    ] {
        let implementation: syn::ItemImpl = syn::parse2(expansion(source).unwrap()).unwrap();
        assert!(implementation.generics.where_clause.is_none());
    }
    let implementation: syn::ItemImpl = syn::parse2(
        expansion("#[display(\"{value}\")] struct Chain<T> { value: other::Chain<T> }").unwrap(),
    )
    .unwrap();
    assert_eq!(
        implementation
            .generics
            .where_clause
            .unwrap()
            .predicates
            .len(),
        1
    );
    let implementation: syn::ItemImpl = syn::parse2(expansion("#[display(\"{value}\")] struct Chain<T> where Self: Source<T> { value: <Self as Source<T>>::Value }").unwrap()).unwrap();
    assert_eq!(
        implementation
            .generics
            .where_clause
            .unwrap()
            .predicates
            .len(),
        2
    );
}

#[test]
fn raw_names_unicode_and_generic_collisions_are_rewritten() {
    let expanded = expansion("#[display(\"{type} {café} {__ergonomics_argument0}\")] struct Value<const __ergonomics_formatter0: usize> { r#type: u8, café: u8, __ergonomics_argument0: u8 }").unwrap().to_string();
    assert!(expanded.contains("__ergonomics_formatter1"));
    assert!(expanded.contains("{__ergonomics_argument1}"));
    assert!(expanded.contains("self . r#type"));
    assert!(!expanded.contains("\"{type}"));
}

#[test]
fn enum_arguments_format_actual_fields_and_ignore_unused_payloads() {
    let expanded = expansion("enum Value<T> { #[display(\"{0:p}\")] Pointer(*const T, T), #[display(\"nothing\")] Unused(T) }").unwrap().to_string();
    assert!(expanded.contains("Pointer (__ergonomics_field0 , _)"));
    assert!(expanded.contains("= * __ergonomics_field0"));
    assert!(expanded.contains("Unused (_ )") || expanded.contains("Unused (_)"));
    assert!(!expanded.contains("ref "));
}
