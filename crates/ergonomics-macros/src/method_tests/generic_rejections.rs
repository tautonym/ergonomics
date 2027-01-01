use super::{generated, rejected};

#[test]
fn nested_owner_parameters_require_an_explicit_direct_owner_position() {
    for source in [
        "fn act<T>(owner: &Owner<Vec<T>>) {}",
        "fn act<T>(owner: &Owner<(T,)>) {}",
        "fn act<'a>(owner: &Owner<&'a str>) {}",
        "fn act<const N: usize>(owner: &Owner<{ N + 1 }>) {}",
    ] {
        rejected(
            "",
            source,
            "method owner parameters must appear directly as generic arguments",
        );
    }
}

#[test]
fn associated_owner_arguments_are_not_treated_as_constraining_parameters() {
    for source in [
        "fn act<T: Source>(owner: &Owner<T::Item>) {}",
        "fn act<T: Source>(owner: &Owner<<T as Source>::Item>) {}",
    ] {
        rejected(
            "",
            source,
            "method owner arguments do not support associated type projections",
        );
    }
    for source in [
        "fn act<T>(owner: &Owner<Item = T>) {}",
        "fn act<T>(owner: &Owner<Item: Clone>) {}",
    ] {
        rejected(
            "",
            source,
            "method owner arguments do not support associated bindings or constraints",
        );
    }
}

#[test]
fn owner_lifetimes_are_visible_and_declared() {
    for source in [
        "fn act(owner: &Owner<'_>) {}",
        "fn act(owner: &Owner<'unknown>) {}",
    ] {
        rejected(
            "",
            source,
            "method owner lifetimes require a named function lifetime parameter or 'static",
        );
    }
    for source in [
        "fn act(owner: &Owner<&str>) {}",
        "fn act(owner: &Owner<&'_ str>) {}",
    ] {
        rejected(
            "",
            source,
            "method owner arguments require explicit lifetimes",
        );
    }
}

#[test]
fn generic_defaults_are_not_moved_into_an_impl_declaration() {
    for source in [
        "fn act<T = u8>(owner: &Owner<T>) {}",
        "fn act<const N: usize = 3>(owner: &Owner<N>) {}",
    ] {
        rejected(
            "",
            source,
            "method owner parameters do not support generic defaults",
        );
    }
}

#[test]
fn opaque_const_expressions_cannot_hide_owner_or_method_dependencies() {
    for source in [
        "fn act<T>(owner: &Owner<{ length!(T) }>) {}",
        "fn act<T>(owner: &Owner<T>) where [u8; length!()]: Clone {}",
    ] {
        rejected(
            "",
            source,
            "method generic-owner inference cannot inspect macros in owner arguments or bounds",
        );
    }
}

#[test]
fn mixed_predicate_level_higher_ranked_bounds_need_separate_predicates() {
    rejected("",
        "fn act<T, U>(owner: &Owner<T>, value: U) where for<'a> T: Read<'a> + Encode<U> {}",
        "method cannot split a higher-ranked where predicate between owner and method scopes; write separate predicates",
    );
}

#[test]
fn consuming_lifetime_owner_requires_explicit_outer_output_lifetimes() {
    for output in ["&str", "&'_ str", "Option<&str>", "View<'_>"] {
        rejected("", &format!("fn act<'a>(owner: Owner<'a>) -> {output} {{ todo!() }}"),
            "consuming methods on lifetime-bearing generic owners require explicit output lifetimes");
    }
}

#[test]
fn nested_function_output_elision_uses_its_own_scope() {
    for output in ["fn(&str) -> &str", "Box<dyn Fn(&str) -> &str>"] {
        let source = format!("fn act<'a>(owner: Owner<'a>) -> {output} {{ todo!() }}");
        let (original, _, method) = generated("", &source);
        assert_eq!(original.sig.output, method.sig.output);
    }
}

#[test]
fn owner_const_parameter_type_cannot_capture_an_operation_parameter() {
    rejected(
        "",
        "fn act<U, const N: U>(owner: &Owner<N>) {}",
        "method owner const parameter types cannot depend on method parameters",
    );
}

#[test]
fn generic_intermediate_owner_segments_remain_outside_nominal_owner_inference() {
    rejected("", "fn act<T>(owner: &Outer<T>::Inner) {}",
        "method receiver requires a nominal owner path with generic arguments only on its final segment");
}

#[test]
fn anonymous_owner_type_arguments_require_a_named_parameter() {
    rejected(
        "",
        "fn act(owner: &Owner<impl Clone>) {}",
        "method owner arguments require named types; replace impl Trait with a declared type parameter",
    );
}
