use super::*;
use syn::{GenericParam, ImplItem, Item, Type};

#[test]
fn accepts_argument_position_impl_trait() {
    file(quote! { impl Worker { #[builder] fn read(&self, value: impl AsRef<str>) {} } });
}

#[test]
fn anonymous_inputs_do_not_change_entry_or_builder_generic_arity() {
    let generated = file(quote! {
        impl<T> Worker<T> {
            #[builder]
            fn read<U, const N: usize>(&self, value: impl Into<U>) -> [U; N] { todo!() }
        }
    });
    let entry = method(&generated, "read_builder");
    let named = entry
        .sig
        .generics
        .params
        .iter()
        .filter_map(|parameter| match parameter {
            GenericParam::Type(value) => Some(value.ident.to_string()),
            GenericParam::Const(value) => Some(value.ident.to_string()),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(named, ["U", "N"]);
    let builder = generated
        .items
        .iter()
        .find_map(|item| match item {
            Item::Struct(value) if value.ident == "WorkerReadBuilder" => Some(value),
            _ => None,
        })
        .unwrap();
    let names = builder
        .generics
        .params
        .iter()
        .filter_map(|parameter| match parameter {
            GenericParam::Type(value) => Some(value.ident.to_string()),
            GenericParam::Const(value) => Some(value.ident.to_string()),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(names, ["T", "U", "N", "__ErgonomicsState"]);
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
}

#[test]
fn setter_declares_and_checks_the_anonymous_value_type() {
    let generated = file(quote! {
        impl Worker {
            #[builder]
            fn read<U>(&self, value: impl Into<U> + Send + 'static) -> U { value.into() }
        }
    });
    let setter = method(&generated, "value");
    let GenericParam::Type(parameter) = setter.sig.generics.params.first().unwrap() else {
        panic!()
    };
    assert_eq!(
        parameter.bounds,
        ::syn::parse_quote!(Into<U> + Send + 'static)
    );
    let name = &parameter.ident;
    assert!(quote!(#setter)
        .to_string()
        .contains(&quote!(Set<#name>).to_string()));
    let call_impl = completion(&generated);
    assert!(call_impl
        .generics
        .params
        .iter()
        .any(|generic| generic == &GenericParam::Type(parameter.clone())));
    assert!(quote!(#call_impl)
        .to_string()
        .contains(&quote!(Set<#name>).to_string()));
}

#[test]
fn multiple_anonymous_inputs_have_independent_setter_types() {
    let generated = file(quote! {
        impl Worker {
            #[builder]
            fn read(&self, left: impl AsRef<str>, right: impl AsRef<str>) {}
        }
    });
    let left = method(&generated, "left").sig.generics;
    let right = method(&generated, "right").sig.generics;
    assert_ne!(left.params, right.params);
    assert_eq!(left.params.len(), 1);
    assert_eq!(right.params.len(), 1);
}

#[test]
fn concrete_inputs_keep_required_diagnostics_beside_anonymous_slots() {
    let generated = expansion(quote! {
        impl Worker { #[builder] fn read(&self, value: impl Copy, count: usize) {} }
    })
    .to_string();
    assert!(generated.contains("Required_count"));
    assert!(!generated.contains("Required_value"));
    assert!(generated.contains("resolve_required"));
}

#[test]
fn self_in_anonymous_bounds_stays_the_authored_owner() {
    let generated = file(quote! {
        impl<T> Worker<T> {
            #[builder]
            fn read(&self, value: impl AsRef<Self> + Into<<Self as Policy>::Item>) {}
        }
    });
    let setter = method(&generated, "value");
    let GenericParam::Type(parameter) = setter.sig.generics.params.first().unwrap() else {
        panic!()
    };
    assert_eq!(
        parameter.bounds,
        ::syn::parse_quote!(AsRef<Worker::<T>> + Into<<Worker::<T> as Policy>::Item>)
    );
}

#[test]
fn higher_ranked_and_associated_constraints_are_preserved() {
    let generated = file(quote! {
        impl Worker {
            #[builder]
            fn read(&self, visit: impl for<'a> Fn(&'a str) -> &'a str,
                values: impl Iterator<Item: core::fmt::Display>) {}
        }
    });
    let visit = method(&generated, "visit");
    let GenericParam::Type(parameter) = visit.sig.generics.params.first().unwrap() else {
        panic!()
    };
    assert_eq!(
        parameter.bounds,
        ::syn::parse_quote!(for<'a> Fn(&'a str) -> &'a str)
    );
    let values = method(&generated, "values");
    let GenericParam::Type(parameter) = values.sig.generics.params.first().unwrap() else {
        panic!()
    };
    assert_eq!(
        parameter.bounds,
        ::syn::parse_quote!(Iterator<Item: core::fmt::Display>)
    );
}

#[test]
fn fresh_value_types_do_not_shadow_named_signature_items() {
    let generated = file(quote! {
        impl Worker {
            #[builder]
            fn read(&self, value: impl __ErgonomicsInput1) -> __ErgonomicsInput1_ { todo!() }
        }
    });
    let setter = method(&generated, "value");
    let GenericParam::Type(parameter) = setter.sig.generics.params.first().unwrap() else {
        panic!()
    };
    assert_eq!(parameter.ident, "__ErgonomicsInput1__");
}

#[test]
fn explicit_required_is_allowed_without_conversion_or_fallback() {
    let generated = file(quote! {
        impl Worker { #[builder] fn read(&self, #[builder(required)] value: impl Copy) {} }
    });
    assert_eq!(method(&generated, "value").sig.generics.params.len(), 1);
}

#[test]
fn anonymous_values_do_not_enter_authored_method_turbofish() {
    let generated = file(quote! {
        impl<T> Worker<T> {
            #[builder]
            async fn read<U, const N: usize>(&mut self, value: impl Into<U>) -> U { value.into() }
        }
    });
    let call = method(&generated, "call");
    let body = quote!(#call).to_string();
    assert!(body.contains(":: read :: < U , { N } >"));
    assert_eq!(body.matches(". await").count(), 1);
    assert_eq!(body.matches(":: read").count(), 1);
}

#[test]
fn opaque_output_retains_exact_static_and_anonymous_set_slots() {
    let generated = file(quote! {
        impl Worker {
            #[builder]
            fn read(&self, value: impl Copy, count: usize) -> impl Copy { count }
        }
    });
    let call_impl = completion(&generated);
    let Type::Path(path) = call_impl.self_ty.as_ref() else {
        panic!()
    };
    assert_eq!(quote!(#path).to_string().matches(":: Set <").count(), 3);
    assert!(!quote!(#call_impl).to_string().contains("Required_count"));
}

fn completion(generated: &syn::File) -> &syn::ItemImpl {
    generated
        .items
        .iter()
        .find_map(|item| match item {
            Item::Impl(value)
                if value.items.iter().any(|item| {
                    matches!(item,
            ImplItem::Fn(method) if method.sig.ident == "call")
                }) =>
            {
                Some(value)
            }
            _ => None,
        })
        .unwrap()
}
