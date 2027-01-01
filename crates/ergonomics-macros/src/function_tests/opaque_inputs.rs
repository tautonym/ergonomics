use super::*;
use syn::{GenericParam, ImplItem, Item};

#[test]
fn accepts_the_former_argument_position_impl_trait_rejection() {
    file("fn value(item: impl Display) {}");
}

#[test]
fn accepts_iterators_callbacks_futures_and_opaque_results() {
    for source in [
        "fn read<T>(items: impl IntoIterator<Item = T>, encode: impl FnMut(T) -> String) {}",
        "fn borrow<'a, T: 'a>(input: impl Into<&'a T>) -> &'a T { input.into() }",
        "fn visit(callback: impl for<'a> Fn(&'a str) -> &'a str) {}",
        "fn inspect(items: impl Iterator<Item: Display>) {}",
        "async fn wait(ready: impl Future<Output = ()> + Send) { ready.await }",
        "fn opaque(input: impl Copy, count: usize) -> impl Copy { count }",
    ] {
        file(source);
    }
}

#[test]
fn entry_and_builder_keep_only_authored_generic_arguments() {
    let generated =
        file("fn read<'a, T, const N: usize>(value: impl Into<T> + 'a) -> [T; N] { todo!() }");
    let entry = function(&generated, "read_builder");
    assert_eq!(generic_names(&entry.sig.generics), ["a", "T", "N"]);
    let builder = generated
        .items
        .iter()
        .find_map(|item| match item {
            Item::Struct(value) if value.ident == "ReadBuilder" => Some(value),
            _ => None,
        })
        .unwrap();
    assert_eq!(
        generic_names(&builder.generics),
        ["a", "T", "N", "__ErgonomicsState"]
    );
    let marker = builder
        .fields
        .iter()
        .find(|field| {
            field
                .ident
                .as_ref()
                .is_some_and(|name| name == "__ergonomics_marker")
        })
        .unwrap();
    assert!(!quote!(#marker).to_string().contains("__ErgonomicsInput"));
    assert!(!quote!(#entry).to_string().contains("__ErgonomicsInput"));
}

#[test]
fn setter_and_completion_keep_the_complete_anonymous_bound() {
    let generated = file("fn read<T>(value: impl Into<T> + Send + 'static) -> T { value.into() }");
    let setter = method(&generated, "value");
    let GenericParam::Type(parameter) = setter.sig.generics.params.first().unwrap() else {
        panic!()
    };
    assert_eq!(
        parameter.bounds,
        ::syn::parse_quote!(Into<T> + Send + 'static)
    );
    let name = &parameter.ident;
    assert!(quote!(#setter)
        .to_string()
        .contains(&quote!(Set<#name>).to_string()));
    let call = completion(&generated);
    assert!(call
        .generics
        .params
        .iter()
        .any(|value| value == &GenericParam::Type(parameter.clone())));
    assert!(quote!(#call)
        .to_string()
        .contains(&quote!(Set<#name>).to_string()));
}

#[test]
fn each_anonymous_input_gets_an_independent_setter_type() {
    let generated = file("fn read(left: impl AsRef<str>, right: impl AsRef<str>) {}");
    let left = &method(&generated, "left").sig.generics.params;
    let right = &method(&generated, "right").sig.generics.params;
    assert_eq!(left.len(), 1);
    assert_eq!(right.len(), 1);
    assert_ne!(left, right);
}

#[test]
fn keeps_original_function_signature_body_and_attributes() {
    let source = "#[must_use] #[track_caller] pub(crate) fn read<T>(#[builder(required)] mut value: impl FnMut() -> T) -> T { value() }";
    let generated = file(source);
    let mut expected: ItemFn = syn::parse_str(source).unwrap();
    expected
        .attrs
        .insert(0, ::syn::parse_quote!(#[allow(clippy::needless_lifetimes)]));
    for argument in &mut expected.sig.inputs {
        if let FnArg::Typed(argument) = argument {
            argument.attrs.clear();
        }
    }
    assert_eq!(function(&generated, "read"), &expected);
    let call = method(&generated, "call");
    assert!(call
        .attrs
        .iter()
        .any(|attribute| attribute.path().is_ident("must_use")));
    assert!(call
        .attrs
        .iter()
        .any(|attribute| attribute.path().is_ident("track_caller")));
}

#[test]
fn concrete_inputs_keep_required_diagnostics_and_lazy_defaults() {
    let generated = expansion("fn read(value: impl Copy, count: usize, #[builder(default = default_count())] limit: usize) {}").unwrap().to_string();
    assert!(generated.contains("Required_count"));
    assert!(!generated.contains("Required_value"));
    assert!(generated.contains("resolve_required"));
    assert!(generated.contains("|| default_count ()"));
}

#[test]
fn callback_and_associated_constraints_keep_authored_bounds() {
    let generated = file("fn read(visit: impl for<'a> Fn(&'a str) -> &'a str, items: impl Iterator<Item: Display>) {}");
    for (name, expected) in [
        ("visit", quote!(for<'a> Fn(&'a str) -> &'a str)),
        ("items", quote!(Iterator<Item: Display>)),
    ] {
        let GenericParam::Type(parameter) = method(&generated, name)
            .sig
            .generics
            .params
            .first()
            .unwrap()
        else {
            panic!()
        };
        let bounds = &parameter.bounds;
        assert_eq!(quote!(#bounds).to_string(), expected.to_string());
    }
}

#[test]
fn fresh_anonymous_names_do_not_shadow_signature_items() {
    let generated =
        file("fn read(value: impl __ErgonomicsInput0) -> __ErgonomicsInput0_ { todo!() }");
    let GenericParam::Type(parameter) = method(&generated, "value")
        .sig
        .generics
        .params
        .first()
        .unwrap()
    else {
        panic!()
    };
    assert_eq!(parameter.ident, "__ErgonomicsInput0__");
}

#[test]
fn anonymous_types_do_not_enter_the_original_function_turbofish() {
    let generated =
        file("async fn read<T, const N: usize>(value: impl Into<T>) -> [T; N] { todo!() }");
    let call = method(&generated, "call");
    let body = quote!(#call).to_string();
    assert!(body.contains("read :: < T , N >"));
    assert_eq!(body.matches(". await").count(), 1);
    assert_eq!(body.matches("read ::").count(), 1);
}

#[test]
fn opaque_outputs_use_exact_set_states_for_all_required_inputs() {
    let generated = file("fn read(value: impl Copy, count: usize) -> impl Copy { count }");
    let call = completion(&generated);
    let self_ty = &call.self_ty;
    assert_eq!(quote!(#self_ty).to_string().matches(":: Set <").count(), 2);
    assert!(!quote!(#call).to_string().contains("Required_count"));
}

#[test]
fn explicit_required_keeps_the_anonymous_value_without_conversion() {
    let generated =
        file("fn read(#[builder(required)] value: impl Into<String>) -> String { value.into() }");
    let setter = method(&generated, "value");
    let tokens = quote!(#setter).to_string();
    assert_eq!(setter.sig.generics.params.len(), 1);
    assert!(!tokens.contains(":: into"));
    assert!(!tokens.contains(". into"));
}

fn file(source: &str) -> syn::File {
    syn::parse2(expansion(source).unwrap()).unwrap()
}

fn function<'a>(file: &'a syn::File, name: &str) -> &'a ItemFn {
    file.items
        .iter()
        .find_map(|item| match item {
            Item::Fn(value) if value.sig.ident == name => Some(value),
            _ => None,
        })
        .unwrap()
}

fn method<'a>(file: &'a syn::File, name: &str) -> &'a syn::ImplItemFn {
    file.items
        .iter()
        .find_map(|item| match item {
            Item::Impl(value) => value.items.iter().find_map(|item| match item {
                ImplItem::Fn(value) if value.sig.ident == name => Some(value),
                _ => None,
            }),
            _ => None,
        })
        .unwrap()
}

fn completion(file: &syn::File) -> &syn::ItemImpl {
    file.items
        .iter()
        .find_map(|item| match item {
            Item::Impl(value)
                if value.items.iter().any(
                    |item| matches!(item, ImplItem::Fn(value) if value.sig.ident == "call"),
                ) =>
            {
                Some(value)
            }
            _ => None,
        })
        .unwrap()
}

fn generic_names(generics: &syn::Generics) -> Vec<String> {
    generics
        .params
        .iter()
        .map(|parameter| match parameter {
            GenericParam::Lifetime(value) => value.lifetime.ident.to_string(),
            GenericParam::Type(value) => value.ident.to_string(),
            GenericParam::Const(value) => value.ident.to_string(),
        })
        .collect()
}
