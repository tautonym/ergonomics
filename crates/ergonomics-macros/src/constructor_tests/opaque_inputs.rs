use super::opaque_support::*;
use super::*;
use ::syn::{GenericParam, Item};

#[test]
fn accepts_the_former_anonymous_input_rejection() {
    file("impl Store { #[builder] fn new(input: impl AsRef<str>) -> Self { todo!() } }");
}

#[test]
fn accepts_anonymous_bounds_with_owner_generics_and_opaque_errors() {
    for source in [
        "impl<T> Store<T> { #[builder] fn new(value: impl Into<T>) -> Self { todo!() } }",
        "impl<'a> View<'a> { #[builder] fn new(value: impl Into<&'a str>) -> Result<Self, &'a str> { todo!() } }",
        "impl Store { #[builder] fn new(value: impl for<'a> Fn(&'a str) -> &'a str) -> Self { todo!() } }",
        "impl Store { #[builder] fn new(items: impl Iterator<Item: Display>) -> Self { todo!() } }",
        "impl Store { #[builder] fn new(input: impl Copy) -> Result<Self, impl Display> { todo!() } }",
        "impl Store { #[builder] fn new(ready: impl Future<Output = ()>) -> Self { todo!() } }",
    ] {
        file(source);
    }
}

#[test]
fn entry_and_builder_keep_only_authored_owner_generics() {
    let generated = file("impl<'a, T, const N: usize> Store<'a, T, N> { #[builder] fn new(value: impl Into<T> + 'a) -> Self { todo!() } }");
    let entry = method(&generated, "builder");
    assert!(entry.sig.generics.params.is_empty());
    let entry_impl = implementation(&generated, "builder");
    assert_eq!(generic_names(&entry_impl.generics), ["a", "T", "N"]);
    let builder = generated
        .items
        .iter()
        .find_map(|item| match item {
            Item::Struct(value) if value.ident == "StoreBuilder" => Some(value),
            _ => None,
        })
        .unwrap();
    assert_eq!(
        generic_names(&builder.generics),
        ["a", "T", "N", "__ErgonomicsState"]
    );
    assert!(!quote!(#builder).to_string().contains("__ErgonomicsInput"));
    assert!(!quote!(#entry_impl)
        .to_string()
        .contains("__ErgonomicsInput"));
}

#[test]
fn each_setter_and_completion_keep_the_full_anonymous_bound() {
    let generated = file("impl<T> Store<T> { #[builder] fn new(value: impl Into<T> + Send + 'static) -> Self { todo!() } }");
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
    let completion = implementation(&generated, "build");
    assert!(completion
        .generics
        .params
        .iter()
        .any(|value| value == &GenericParam::Type(parameter.clone())));
    assert!(quote!(#completion)
        .to_string()
        .contains(&quote!(Set<#name>).to_string()));
}

#[test]
fn separate_anonymous_inputs_get_separate_setter_types() {
    let generated = file("impl Store { #[builder] fn new(left: impl AsRef<str>, right: impl AsRef<str>) -> Self { todo!() } }");
    let left = &method(&generated, "left").sig.generics.params;
    let right = &method(&generated, "right").sig.generics.params;
    assert_eq!(left.len(), 1);
    assert_eq!(right.len(), 1);
    assert_ne!(left, right);
}

#[test]
fn retains_original_constructor_signature_body_and_attributes() {
    let source = "impl<T> Store<T> { #[builder] #[must_use] #[track_caller] pub(crate) fn new(#[builder(required)] mut value: impl FnMut() -> T) -> Self { Self(value()) } }";
    let generated = file(source);
    let mut expected: ItemImpl = syn::parse_str(source).unwrap();
    let ImplItem::Fn(expected) = expected.items.first_mut().unwrap() else {
        panic!()
    };
    expected
        .attrs
        .retain(|attr| !attr.path().is_ident("builder"));
    expected
        .attrs
        .push(::syn::parse_quote!(#[allow(clippy::needless_lifetimes)]));
    for argument in &mut expected.sig.inputs {
        if let FnArg::Typed(argument) = argument {
            argument.attrs.clear();
        }
    }
    assert_eq!(method(&generated, "new"), expected);
    let finish = method(&generated, "build");
    for name in ["must_use", "track_caller"] {
        assert!(finish.attrs.iter().any(|attr| attr.path().is_ident(name)));
    }
}

#[test]
fn normalizes_self_in_anonymous_bounds_and_keeps_specialization() {
    let generated = file("impl<T> crate::model::Store<Vec<T>> { #[builder] fn new(source: impl Into<Self>, visit: impl FnOnce(&Self)) -> Result<Self, Error> where Self: Sized { todo!() } }");
    for (name, expected) in [
        ("source", quote!(Into<crate::model::Store::<Vec<T>>>)),
        ("visit", quote!(FnOnce(&crate::model::Store::<Vec<T>>))),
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
        let expected: syn::TypeParamBound = syn::parse2(expected).unwrap();
        assert_eq!(parameter.bounds.len(), 1);
        assert_eq!(parameter.bounds.first(), Some(&expected));
    }
    let finish = method(&generated, "build");
    let syn::Stmt::Expr(syn::Expr::Call(proof), None) = finish.block.stmts.last().unwrap() else {
        panic!()
    };
    let syn::Expr::Call(call) = proof.args.first().unwrap() else {
        panic!()
    };
    let expected: syn::Expr = ::syn::parse_quote!(<crate::model::Store<Vec<T>>>::new);
    assert_eq!(call.func.as_ref(), &expected);
    assert_eq!(call.args.len(), 2);
}

#[test]
fn keeps_associated_types_and_higher_ranked_callback_bounds() {
    let generated = file("impl Store { #[builder] fn new(value: impl Into<<Self as Source>::Item>, visit: impl for<'a> Fn(&'a str) -> &'a str, items: impl Iterator<Item: Display>) -> Self { todo!() } }");
    for (name, expected) in [
        ("value", quote!(Into<<Store as Source>::Item>)),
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
        let expected: syn::TypeParamBound = syn::parse2(expected).unwrap();
        assert_eq!(parameter.bounds.len(), 1);
        assert_eq!(parameter.bounds.first(), Some(&expected));
    }
}

#[test]
fn named_inputs_keep_diagnostics_and_lazy_owner_defaults() {
    let generated = expansion("impl Store { #[builder] fn new(value: impl Copy, count: usize, #[builder(default = Self::LIMIT)] limit: usize) -> Self { todo!() } }").to_string();
    assert!(generated.contains("Required_count"));
    assert!(!generated.contains("Required_value"));
    assert!(generated.contains("resolve_required"));
    assert!(generated.contains("|| Store :: LIMIT"));
}

#[test]
fn opaque_error_completion_keeps_exact_set_states() {
    let generated = file("impl Store { #[builder] fn new(value: impl Copy, count: usize) -> Result<Self, impl Display> { todo!() } }");
    let completion = implementation(&generated, "build");
    let state = &completion.self_ty;
    assert_eq!(quote!(#state).to_string().matches(":: Set <").count(), 2);
    assert!(!quote!(#completion).to_string().contains("Required_count"));
}

#[test]
fn anonymous_names_avoid_bounds_and_owner_arguments() {
    let generated = file("impl Store<__ErgonomicsInput0_> { #[builder] fn new(value: impl __ErgonomicsInput0) -> Self { todo!() } }");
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
fn explicit_required_does_not_convert_the_supplied_value() {
    let generated = file("impl Store { #[builder] fn new(#[builder(required)] value: impl Into<String>) -> Self { todo!() } }");
    let setter = method(&generated, "value");
    let tokens = quote!(#setter).to_string();
    assert_eq!(setter.sig.generics.params.len(), 1);
    assert!(!tokens.contains(":: into"));
    assert!(!tokens.contains(". into"));
}

#[test]
fn selected_constructor_and_method_share_the_existing_frontend() {
    let tokens = crate::frontend::expand_builder(
        TokenStream::new(),
        quote! {
            impl Store {
                #[builder]
                fn new(value: impl Into<String>) -> Self { todo!() }
                #[builder]
                fn push(&mut self, value: impl Into<String>) {}
            }
        },
    )
    .unwrap();
    let generated: syn::File = syn::parse2(tokens).unwrap();
    assert!(method(&generated, "builder").sig.generics.params.is_empty());
    assert!(method(&generated, "push_builder")
        .sig
        .generics
        .params
        .iter()
        .all(|parameter| matches!(parameter, GenericParam::Lifetime(_))));
    method(&generated, "build");
    method(&generated, "call");
}
