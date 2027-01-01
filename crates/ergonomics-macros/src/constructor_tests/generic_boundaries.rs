use super::{generic_support::*, *};

#[test]
fn generic_constructor_names_must_be_distinct_across_scopes() {
    for source in [
        "impl<T> Store<T> { #[builder] fn new<T>(value:T)->Self { todo!() } }",
        "impl<'a> Store<'a> { #[builder] fn new<'a>(value:&'a str)->Self { todo!() } }",
        "impl<const N:usize> Store<N> { #[builder] fn new<const N:usize>()->Self { todo!() } }",
        "impl<T> Store<T> { #[builder] fn new<const T:usize>()->Self { todo!() } }",
    ] {
        assert!(error(source.parse().unwrap())
            .contains("names must be distinct across the impl and method"));
    }
}

#[test]
fn method_parameters_cannot_hide_the_builder_type() {
    for source in [
        "impl Store { #[builder] fn new<StoreBuilder>()->Self { todo!() } }",
        "impl Store { #[builder] fn new<r#StoreBuilder>()->Self { todo!() } }",
        "impl Store { #[builder] fn new<const StoreBuilder:usize>()->Self { todo!() } }",
    ] {
        assert!(
            error(source.parse().unwrap()).contains("conflicts with the generated builder type")
        );
    }
}

#[test]
fn conditional_method_generic_parameters_keep_the_constructor_boundary() {
    for parameter in [
        "#[cfg(feature=\"value\")] T",
        "#[cfg_attr(feature=\"value\", allow(unused))] 'a",
        "#[cfg(feature=\"value\")] const N: usize",
    ] {
        let source =
            format!("impl Store {{ #[builder] fn new<{parameter}>()->Self {{ todo!() }} }}");
        assert!(error(source.parse().unwrap()).contains("conditional attributes"));
    }
}

#[test]
fn defaulted_method_parameters_are_rejected_without_silent_stripping() {
    for parameter in ["T=u8", "const N:usize=3"] {
        let source =
            format!("impl Store {{ #[builder] fn new<{parameter}>()->Self {{ todo!() }} }}");
        assert!(
            error(source.parse().unwrap()).contains("method generic parameters without defaults")
        );
    }
}

#[test]
fn method_type_parameters_cannot_capture_owner_type_or_module_roots() {
    for source in [
        "impl Store { #[builder] fn new<Store>()->Self { todo!() } }",
        "impl model::Store { #[builder] fn new<model>()->Self { todo!() } }",
        "impl Store<String> { #[builder] fn new<String>()->Self { todo!() } }",
        "impl Store<model::Item> { #[builder] fn new<model>()->Self { todo!() } }",
        "impl Store<{model::COUNT}> { #[builder] fn new<model>()->Self { todo!() } }",
        "impl r#type { #[builder] fn new<r#type>()->Self { todo!() } }",
    ] {
        assert!(error(source.parse().unwrap()).contains("hides part of the owner type"));
    }
}

#[test]
fn method_const_parameters_cannot_capture_owner_value_roots() {
    for source in [
        "impl Store<COUNT> { #[builder] fn new<const COUNT:usize>()->Self { todo!() } }",
        "impl Store<{COUNT}> { #[builder] fn new<const COUNT:usize>()->Self { todo!() } }",
        "impl Store<[u8;COUNT]> { #[builder] fn new<const COUNT:usize>()->Self { todo!() } }",
        "impl Store<{size()}> { #[builder] fn new<const size:usize>()->Self { todo!() } }",
    ] {
        assert!(error(source.parse().unwrap()).contains("hides part of the owner type"));
    }
}

#[test]
fn qualified_owner_paths_avoid_capture_without_namespace_guessing() {
    for source in [
        "impl crate::Store { #[builder] fn new<Store>()->Self { todo!() } }",
        "impl Store<crate::Item> { #[builder] fn new<Item>()->Self { todo!() } }",
        "impl Store<{crate::COUNT}> { #[builder] fn new<const COUNT:usize>()->Self { todo!() } }",
        "impl Store { #[builder] fn new<const Store:usize>()->Self { todo!() } }",
        "impl ::model::Store { #[builder] fn new<model>()->Self { todo!() } }",
    ] {
        generated(source.parse().unwrap());
    }
}

#[test]
fn method_generics_do_not_enable_async_or_receiver_constructors() {
    for (source, message) in [
        (
            "impl Store { #[builder] async fn new<T>(value:T)->Self { todo!() } }",
            "ordinary synchronous",
        ),
        (
            "impl Store { #[builder] fn new<T>(&self,value:T)->Self { todo!() } }",
            "without a self receiver",
        ),
        (
            "impl Store { #[builder] unsafe fn new<T>(value:T)->Self { todo!() } }",
            "ordinary synchronous",
        ),
    ] {
        assert!(error(source.parse().unwrap()).contains(message));
    }
}

#[test]
fn method_parameters_cannot_capture_owner_bounds() {
    for source in [
        "impl<T: Into<Item>> Store<T> { #[builder] fn new<Item>()->Self { todo!() } }",
        "impl<T> Store<T> where T: Into<Item> { #[builder] fn new<Item>()->Self { todo!() } }",
        "impl<T: Trait<{COUNT}>> Store<T> { #[builder] fn new<const COUNT:usize>()->Self { todo!() } }",
    ] {
        assert!(error(source.parse().unwrap()).contains("hides part of the owner type or bounds"));
    }
}

#[test]
fn method_lifetimes_cannot_capture_owner_higher_ranked_binders() {
    for source in [
        "impl<T: for<'b> Borrow<'b>> Store<T> { #[builder] fn new<'b>(value:&'b str)->Self { todo!() } }",
        "impl<T> Store<T> where T: for<'b> Borrow<'b> { #[builder] fn new<'b>(value:&'b str)->Self { todo!() } }",
    ] {
        assert!(error(source.parse().unwrap()).contains("conflicts with an owner lifetime binder"));
    }
}
