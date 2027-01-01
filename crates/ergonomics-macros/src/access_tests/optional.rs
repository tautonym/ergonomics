use super::super::expand;
use super::expansion;
use super::support::{bounds, implementation, methods};
use quote::{quote, ToTokens};
use syn::{Data, DeriveInput, ItemImpl, Type, TypeGroup};

#[test]
fn optional_views_recognize_only_the_documented_option_paths() {
    for ty in [
        "Option<T>",
        "core::option::Option<T>",
        "::core::option::Option<T>",
        "std::option::Option<T>",
        "::std::option::Option<T>",
        "(Option<T>)",
        "((::core::option::Option<T>))",
    ] {
        for (mode, output, expected_bounds) in [
            (
                "option_ref",
                quote!(-> ::core::option::Option<&T>),
                Vec::<String>::new(),
            ),
            (
                "option_deref",
                quote!(-> ::core::option::Option<&<T as ::core::ops::Deref>::Target>),
                vec![quote!(T: ::core::ops::Deref).to_string()],
            ),
        ] {
            let source = format!("struct Value<T> {{ #[get({mode})] value: {ty} }}");
            let item = implementation(&source);
            let method = methods(&item)[0];
            assert_eq!(
                method.sig.output.to_token_stream().to_string(),
                output.to_string()
            );
            assert_eq!(bounds(method), expected_bounds);
            assert!(method.sig.receiver().unwrap().reference.is_some());
            assert!(method.sig.constness.is_none());
            assert!(item.generics.where_clause.is_none());
        }
    }
}

#[test]
fn invisible_type_groups_are_peeled_without_changing_the_inner_type() {
    let mut input: DeriveInput = syn::parse_quote! {
        struct Value<T> { #[get(option_ref)] value: (Option<T>) }
    };
    let Data::Struct(data) = &mut input.data else {
        unreachable!()
    };
    let field = data.fields.iter_mut().next().unwrap();
    field.ty = Type::Group(TypeGroup {
        group_token: Default::default(),
        elem: Box::new(field.ty.clone()),
    });
    let item: ItemImpl = syn::parse2(expand(input).unwrap()).unwrap();
    assert_eq!(
        methods(&item)[0].sig.output.to_token_stream().to_string(),
        quote!(-> ::core::option::Option<&T>).to_string()
    );
}

#[test]
fn optional_operations_use_core_patterns_and_no_generated_bindings() {
    let item = implementation(
        "struct Value<T> {
            #[get(option_ref)] borrowed: Option<T>,
            #[get(option_deref)] target: Option<T>,
        }",
    );
    for (method, (field, operation)) in methods(&item)
        .iter()
        .zip([("borrowed", "as_ref"), ("target", "as_deref")])
    {
        let expected: syn::Block = syn::parse_str(&format!(
            "{{ match &self.{field} {{
                ::core::option::Option::Some(_) => ::core::option::Option::{operation}(&self.{field}),
                ::core::option::Option::None => ::core::option::Option::None,
            }} }}"
        )).unwrap();
        assert_eq!(
            method.block.to_token_stream().to_string(),
            expected.to_token_stream().to_string()
        );
    }
}

#[test]
fn optional_views_preserve_inner_references_and_existing_owner_constraints() {
    let item = implementation(
        "struct View<'a, T: ?Sized> where T: 'a {
            #[get(option_ref)] value: Option<&'a T>,
            #[get(option_deref)] target: Option<&'a T>,
        }",
    );
    assert_eq!(
        item.generics.where_clause.to_token_stream().to_string(),
        "where T : 'a"
    );
    let methods = methods(&item);
    assert_eq!(
        methods[0].sig.output.to_token_stream().to_string(),
        "-> :: core :: option :: Option < & & 'a T >"
    );
    assert_eq!(
        methods[1].sig.output.to_token_stream().to_string(),
        quote!(-> ::core::option::Option<&<&'a T as ::core::ops::Deref>::Target>).to_string()
    );
    assert!(bounds(methods[0]).is_empty());
    assert_eq!(
        bounds(methods[1]),
        [quote!(&'a T: ::core::ops::Deref).to_string()]
    );
    assert!(methods
        .iter()
        .all(|method| method.sig.generics.lifetimes().next().is_none()));
}

#[test]
fn optional_view_keeps_into_independent_and_bare_get_exact() {
    let item = implementation(
        "struct Value<T> {
            #[get(option_ref, name = r#match)] #[into] r#type: Option<T>,
            #[get] exact: Option<T>,
        }",
    );
    let methods = methods(&item);
    assert_eq!(methods[0].sig.ident.to_string(), "r#match");
    assert_eq!(methods[1].sig.ident.to_string(), "into_type");
    assert!(methods[1].sig.receiver().unwrap().reference.is_none());
    assert_eq!(
        methods[1].sig.output.to_token_stream().to_string(),
        "-> Option < T >"
    );
    assert_eq!(
        methods[2].sig.output.to_token_stream().to_string(),
        "-> & Option < T >"
    );
    assert!(bounds(methods[2]).is_empty());
    assert_eq!(
        methods[2].block.to_token_stream().to_string(),
        "{ & self . exact }"
    );
    assert!(expansion(
        "struct Value { #[get(option_ref, name = into_value)] #[into] value: Option<u8> }"
    )
    .unwrap_err()
    .to_string()
    .contains("would generate `into_value` more than once"));
}
