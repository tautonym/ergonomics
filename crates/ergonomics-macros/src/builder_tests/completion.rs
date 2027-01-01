use super::*;

#[test]
fn missing_input_states_include_the_field_name() {
    let output = expansion("struct Request { name: String, timeout: u32 }")
        .unwrap()
        .to_string();
    assert!(output.contains("Missing < __ergonomics_builder_Request :: Field_name >"));
    assert!(output.contains("Missing < __ergonomics_builder_Request :: Field_timeout >"));
    syn::parse2::<syn::File>(output.parse().unwrap()).unwrap();
}

#[test]
fn required_completion_bounds_are_on_the_method_and_optional_bounds_stay_on_the_impl() {
    let file = syn::parse2::<syn::File>(
        expansion(
            "struct Request<T> { payload: String, #[builder(default)] retries: T, #[builder(default = 7)] timeout: usize, note: Option<&'static str> }",
        )
        .unwrap(),
    )
    .unwrap();
    let (implementation, method) = finalizer(&file, "build");
    let implementation_generics = &implementation.generics;
    let implementation_bounds = quote!(#implementation_generics).to_string();
    let implementation_where = &implementation.generics.where_clause;
    let implementation_where = quote!(#implementation_where).to_string();
    let method_where = method.sig.generics.where_clause.as_ref().unwrap();

    assert_eq!(implementation.generics.type_params().count(), 5);
    assert!(implementation_bounds.contains("__ErgonomicsSlot0"));
    assert!(!implementation_where.contains("Required_"));
    assert!(implementation_where.contains("ResolveDefault < T >"));
    assert!(implementation_where.contains("Resolve < usize >"));
    assert!(implementation_where.contains("Resolve < Option < & 'static str > >"));
    assert!(!implementation_where.contains("T : :: core :: default :: Default"));
    assert_eq!(method_where.predicates.len(), 1);
    assert!(quote!(#method_where).to_string().contains(
        "__ErgonomicsSlot0 : __ergonomics_builder_Request :: Required_payload < String >"
    ));
}

#[test]
fn required_extractors_have_a_private_typed_seal_and_only_exact_set_implementations() {
    let file = syn::parse2::<syn::File>(
        expansion(
            "pub struct Request { payload: String, #[builder(required)] token: Option<u8>, note: Option<String>, #[builder(default)] retries: usize }",
        )
        .unwrap(),
    )
    .unwrap();
    let helper = file
        .items
        .iter()
        .find_map(|item| match item {
            syn::Item::Mod(module) => module.content.as_ref().map(|(_, items)| items),
            _ => None,
        })
        .unwrap();
    let seal = helper
        .iter()
        .find_map(|item| match item {
            syn::Item::Mod(module) if module.ident == "__required_private" => Some(module),
            _ => None,
        })
        .unwrap();
    assert!(matches!(seal.vis, Visibility::Inherited));
    let seal_items = &seal.content.as_ref().unwrap().1;
    assert_eq!(seal_items.len(), 2);
    let syn::Item::Impl(seal_impl) = &seal_items[1] else {
        panic!("expected the single typed seal implementation");
    };
    assert_eq!(
        quote!(#seal_impl).to_string(),
        "impl < T > Sealed < T > for super :: Set < T > { }"
    );

    let mut required_traits = Vec::new();
    let mut required_impls = 0;
    for item in helper {
        match item {
            syn::Item::Trait(item) if item.ident.to_string().starts_with("Required_") => {
                let supertraits = &item.supertraits;
                assert_eq!(
                    quote!(#supertraits).to_string(),
                    "__required_private :: Sealed < T >"
                );
                required_traits.push(item.ident.to_string());
            }
            syn::Item::Impl(item)
                if item.trait_.as_ref().is_some_and(|(_, path, _)| {
                    path.segments
                        .last()
                        .unwrap()
                        .ident
                        .to_string()
                        .starts_with("Required_")
                }) =>
            {
                let self_ty = &item.self_ty;
                assert_eq!(quote!(#self_ty).to_string(), "Set < T >");
                required_impls += 1;
            }
            _ => {}
        }
    }
    assert_eq!(required_traits, ["Required_payload", "Required_token"]);
    assert_eq!(required_impls, 2);
}

#[test]
fn completion_messages_cover_all_frontends_and_preserve_raw_setter_spelling() {
    let outputs = [
        (
            expansion("struct Request { r#type: usize }").unwrap(),
            "cannot build `Request`: required input `type` is missing",
            "supply `.r#type(...)` before `.build()`",
        ),
        (
            crate::constructor::expand(
                TokenStream::new(),
                quote!(impl Checked { #[builder] fn new(r#type: usize) -> Self { Self } }),
            )
            .unwrap(),
            "cannot build `Checked`: required input `type` is missing",
            "supply `.r#type(...)` before `.build()`",
        ),
        (
            crate::function::expand(
                TokenStream::new(),
                quote!(
                    fn r#match(r#type: usize) -> usize {
                        r#type
                    }
                ),
            )
            .unwrap(),
            "cannot call `r#match`: required input `type` is missing",
            "supply `.r#type(...)` before `.call()`",
        ),
    ];
    for (output, message, label) in outputs {
        syn::parse2::<syn::File>(output.clone()).unwrap();
        let output = output.to_string();
        assert!(output.contains(message), "{output}");
        assert!(output.contains(label), "{output}");
        assert!(output.contains("trait Required_type < T >"));
    }
}

#[test]
fn empty_and_optional_only_builders_do_not_emit_required_support() {
    for source in [
        "struct Empty {}",
        "struct Optional { note: Option<String>, #[builder(default)] retries: usize }",
    ] {
        let output = expansion(source).unwrap();
        let file = syn::parse2::<syn::File>(output.clone()).unwrap();
        assert!(!output.to_string().contains("__required_private"));
        assert!(finalizer(&file, "build")
            .1
            .sig
            .generics
            .where_clause
            .is_none());
    }
}
