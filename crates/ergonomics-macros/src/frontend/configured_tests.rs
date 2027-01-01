use super::prepare;
use quote::ToTokens;
use syn::{Data, DeriveInput, GenericParam};

fn prepared(source: &str) -> DeriveInput {
    prepare(::syn::parse_str(source).unwrap())
}

#[test]
fn named_fields_keep_their_order_types_and_selected_helpers() {
    let input = prepared(
        r#"struct Record {
            #[cfg(feature = "alpha")] #[get] first: u8,
            #[doc = "second"] #[cfg(all())] #[with] second: String,
        }"#,
    );
    let Data::Struct(data) = input.data else {
        panic!("struct");
    };
    let fields: Vec<_> = data.fields.iter().collect();
    assert_eq!(fields[0].ident.as_ref().unwrap(), "first");
    assert_eq!(fields[0].ty.to_token_stream().to_string(), "u8");
    assert!(fields[0].attrs[0].path().is_ident("get"));
    assert_eq!(fields[1].ident.as_ref().unwrap(), "second");
    assert_eq!(fields[1].attrs.len(), 2);
    assert!(fields[1].attrs[0].path().is_ident("doc"));
    assert!(fields[1].attrs[1].path().is_ident("with"));
}

#[test]
fn tuple_positions_are_the_order_supplied_by_rustc() {
    let input = prepared("struct Pair(#[cfg(feature = \"alpha\")] u8, #[cfg(all())] u16);");
    let Data::Struct(data) = input.data else {
        panic!("struct");
    };
    let types: Vec<_> = data
        .fields
        .iter()
        .map(|field| field.ty.to_token_stream().to_string())
        .collect();
    assert_eq!(types, ["u8", "u16"]);
    assert!(data.fields.iter().all(|field| field.attrs.is_empty()));
}

#[test]
fn enum_variants_and_their_payloads_are_prepared_independently() {
    let input = prepared(
        r#"enum Event {
            #[cfg(feature = "alpha")] #[variant(is)] Unit,
            #[cfg(all())] Tuple(#[cfg(all())] #[debug(skip)] u8),
            Named { #[cfg(all())] #[debug(show)] value: u16 },
        }"#,
    );
    let Data::Enum(data) = input.data else {
        panic!("enum");
    };
    assert_eq!(data.variants.len(), 3);
    assert!(data.variants[0].attrs[0].path().is_ident("variant"));
    assert!(data.variants[1].attrs.is_empty());
    for variant in data.variants.iter().skip(1) {
        let field = variant.fields.iter().next().unwrap();
        assert_eq!(field.attrs.len(), 1);
        assert!(field.attrs[0].path().is_ident("debug"));
    }
}

#[test]
fn lifetime_type_and_const_parameters_keep_other_attributes_and_bounds() {
    let input = prepared(
        r#"struct Record<
            #[cfg(all())] 'a: 'static,
            #[cfg(all())] #[doc = "type"] T: Clone,
            #[cfg(feature = "alpha")] const N: usize = 2,
        > where T: 'a { value: &'a [T; N] }"#,
    );
    assert_eq!(input.generics.params.len(), 3);
    for parameter in &input.generics.params {
        let attributes = match parameter {
            GenericParam::Lifetime(parameter) => &parameter.attrs,
            GenericParam::Type(parameter) => &parameter.attrs,
            GenericParam::Const(parameter) => &parameter.attrs,
        };
        assert!(attributes
            .iter()
            .all(|attribute| !attribute.path().is_ident("cfg")));
    }
    let GenericParam::Type(parameter) = &input.generics.params[1] else {
        panic!("type parameter");
    };
    assert!(parameter.attrs[0].path().is_ident("doc"));
    assert_eq!(parameter.bounds.to_token_stream().to_string(), "Clone");
    assert_eq!(
        input
            .generics
            .where_clause
            .unwrap()
            .to_token_stream()
            .to_string(),
        "where T : 'a"
    );
}

#[test]
fn preparation_does_not_evaluate_the_host_feature_configuration() {
    let input = prepared(
        r#"struct Record { #[cfg(feature = "__unavailable_host_feature")] selected: u8 }"#,
    );
    let Data::Struct(data) = input.data else {
        panic!("struct");
    };
    assert_eq!(data.fields.len(), 1);
    assert!(data.fields.iter().next().unwrap().attrs.is_empty());
}

#[test]
fn remaining_cfg_attr_and_namespaced_attributes_stay_untouched() {
    let source = r#"struct Record {
        #[cfg_attr(feature = "alpha", get)]
        #[application::cfg(selected)]
        value: u8,
    }"#;
    let input: DeriveInput = ::syn::parse_str(source).unwrap();
    assert_eq!(prepare(input.clone()), input);
}

#[test]
fn container_attributes_are_not_normalized() {
    let source = r#"#[cfg(feature = "alpha")] #[cfg_attr(all(), debug(explicit))]
        struct Record { #[debug(show)] value: u8 }"#;
    let input: DeriveInput = ::syn::parse_str(source).unwrap();
    assert_eq!(prepare(input.clone()), input);
}

#[test]
fn nested_types_expressions_and_opaque_helpers_stay_untouched() {
    let source = r#"struct Record {
        #[builder(default = { #[cfg(feature = "alpha")] let count = 1; count })]
        #[custom(#[cfg(feature = "alpha")] arbitrary tokens)]
        value: [u8; { #[cfg(feature = "alpha")] let count = 1; count }],
    }"#;
    let input: DeriveInput = ::syn::parse_str(source).unwrap();
    assert_eq!(prepare(input.clone()), input);
}

#[test]
fn unsupported_union_fields_stay_untouched() {
    let input: DeriveInput = ::syn::parse_quote! {
        union Value { #[cfg(all())] number: u32 }
    };
    assert_eq!(prepare(input.clone()), input);
}

#[test]
fn ordinary_declarations_are_byte_for_token_identical() {
    for source in [
        "struct Empty;",
        "struct EmptyNamed {}",
        "struct EmptyTuple();",
        "struct Pair<T>(T, u8);",
        "enum Never {}",
        "enum Event { Unit, Tuple(u8), Named { value: bool } }",
        "#[debug(explicit)] struct Record<T> { #[debug(redact)] value: T }",
    ] {
        let input: DeriveInput = ::syn::parse_str(source).unwrap();
        let before = input.to_token_stream().to_string();
        let after = prepare(input).to_token_stream().to_string();
        assert_eq!(before, after, "{source}");
    }
}

#[path = "configured_tests/engines.rs"]
mod engines;
