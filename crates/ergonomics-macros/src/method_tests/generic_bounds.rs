use super::generic_emission::names;
use super::{generated, tokens};

#[test]
fn inline_cross_bounds_do_not_promote_unconstrained_parameters_to_the_impl() {
    let (_, implementation, method) = generated(
        "",
        "fn act<T: ?Sized + Base + Encode<U>, U: Clone>(owner: &Owner<T>, value: U) {}",
    );
    assert_eq!(names(&implementation.generics), ["T"]);
    assert_eq!(names(&method.sig.generics), ["U"]);
    assert_eq!(
        tokens(&implementation.generics.params[0]),
        "T : ? Sized + Base"
    );
    assert_eq!(tokens(&method.sig.generics.params[0]), "U : Clone");
    assert_eq!(
        tokens(method.sig.generics.where_clause.as_ref().unwrap()),
        "where T : Encode < U >"
    );
    assert!(implementation.generics.where_clause.is_none());
}

#[test]
fn where_predicates_split_at_individual_bounds_without_inventing_obligations() {
    let (_, implementation, method) = generated(
        "",
        "fn act<T, U>(owner: &Owner<T>, input: U) where T: Base + Encode<U>, U: Clone {}",
    );
    assert_eq!(
        tokens(implementation.generics.where_clause.as_ref().unwrap()),
        "where T : Base"
    );
    assert_eq!(
        tokens(method.sig.generics.where_clause.as_ref().unwrap()),
        "where T : Encode < U > , U : Clone"
    );
}

#[test]
fn bound_on_a_method_type_stays_entirely_method_local() {
    let (_, implementation, method) = generated(
        "",
        "fn act<U, T>(owner: Owner<T>) -> U where U: From<T> + Clone { todo!() }",
    );
    assert!(implementation.generics.where_clause.is_none());
    assert_eq!(
        tokens(method.sig.generics.where_clause.as_ref().unwrap()),
        "where U : From < T > + Clone"
    );
}

#[test]
fn where_relaxed_sized_stays_in_the_scope_that_declares_the_owner_parameter() {
    let (_, implementation, method) = generated(
        "",
        "fn act<T, U>(owner: &Owner<T>, value: U) where T: ?Sized + Encode<U> {}",
    );
    assert_eq!(
        tokens(implementation.generics.where_clause.as_ref().unwrap()),
        "where T : ? Sized"
    );
    assert_eq!(
        tokens(method.sig.generics.where_clause.as_ref().unwrap()),
        "where T : Encode < U >"
    );
}

#[test]
fn receiver_reference_lifetime_is_not_an_owner_parameter_by_itself() {
    let (_, implementation, method) = generated("",
        "fn act<'data, 'call, T>(owner: &'call Owner<'data, T>, label: &'call str) -> (&'data T, &'call str) where T: 'data { todo!() }",
    );
    assert_eq!(names(&implementation.generics), ["'data", "T"]);
    assert_eq!(names(&method.sig.generics), ["'call"]);
    assert_eq!(tokens(&method.sig.inputs[0]), "& 'call self");
    assert_eq!(
        tokens(implementation.generics.where_clause.as_ref().unwrap()),
        "where T : 'data"
    );
}

#[test]
fn lifetime_bounds_are_partitioned_without_promoting_the_shorter_lifetime() {
    let (_, implementation, method) = generated("",
        "fn act<'data: 'other + 'call, 'other, 'call>(owner: Owner<'data, 'other>, label: &'call str) -> &'call str { label }",
    );
    assert_eq!(names(&implementation.generics), ["'data", "'other"]);
    assert_eq!(names(&method.sig.generics), ["'call"]);
    assert_eq!(tokens(&implementation.generics.params[0]), "'data : 'other");
    assert_eq!(
        tokens(method.sig.generics.where_clause.as_ref().unwrap()),
        "where 'data : 'call"
    );
}

#[test]
fn predicate_level_higher_ranked_bounds_remain_whole_when_their_scope_is_uniform() {
    let (_, implementation, method) = generated("",
        "fn act<T, U>(owner: &Owner<T>, input: U) where for<'a> T: Read<'a> + Base, for<'b> T: Encode<'b, U> {}",
    );
    assert_eq!(
        tokens(implementation.generics.where_clause.as_ref().unwrap()),
        "where for < 'a > T : Read < 'a > + Base"
    );
    assert_eq!(
        tokens(method.sig.generics.where_clause.as_ref().unwrap()),
        "where for < 'b > T : Encode < 'b , U >"
    );
}

#[test]
fn trait_level_higher_ranked_binders_move_with_their_bound() {
    let (_, implementation, method) = generated(
        "",
        "fn act<T, U>(owner: &Owner<T>, input: U) where T: for<'a> Read<'a> + Encode<U> {}",
    );
    assert_eq!(
        tokens(implementation.generics.where_clause.as_ref().unwrap()),
        "where T : for < 'a > Read < 'a >"
    );
    assert_eq!(
        tokens(method.sig.generics.where_clause.as_ref().unwrap()),
        "where T : Encode < U >"
    );
}

#[test]
fn associated_equality_reference_does_not_promote_its_method_parameter() {
    let (_, implementation, method) = generated(
        "",
        "fn act<T, U>(owner: &Owner<T>) -> U where T: Iterator<Item = U> { todo!() }",
    );
    assert_eq!(names(&implementation.generics), ["T"]);
    assert_eq!(names(&method.sig.generics), ["U"]);
    assert!(implementation.generics.where_clause.is_none());
    assert_eq!(
        tokens(method.sig.generics.where_clause.as_ref().unwrap()),
        "where T : Iterator < Item = U >"
    );
}

#[test]
fn only_authored_lint_attributes_cover_the_generated_owner_impl_header() {
    let source = r#"
        #[doc = "Keep API docs on the callable items."]
        #[must_use]
        #[inline]
        #[allow(deprecated)]
        #[warn(unused)]
        #[deny(unused_mut)]
        #[forbid(unsafe_code)]
        fn act<T: Legacy>(owner: &Owner<T>) {}
    "#;
    let (original, implementation, method) = generated("", source);
    assert_eq!(method.attrs, original.attrs);
    let expected = original
        .attrs
        .iter()
        .filter(|attribute| {
            ["allow", "warn", "deny", "forbid"]
                .iter()
                .any(|name| attribute.path().is_ident(name))
        })
        .cloned()
        .collect::<Vec<_>>();
    assert_eq!(implementation.attrs, expected);
    assert_eq!(implementation.attrs.len(), 4);
}

#[test]
fn qualified_associated_projection_bound_retains_its_method_parameter_dependency() {
    let (_, implementation, method) = generated(
        "",
        "fn act<T, Input>(owner: &Owner<T>, input: Input) where T: Source<Input>, <T as Source<Input>>::Item: Clone {}",
    );
    assert_eq!(names(&implementation.generics), ["T"]);
    assert_eq!(names(&method.sig.generics), ["Input"]);
    assert!(implementation.generics.where_clause.is_none());
    assert_eq!(
        tokens(method.sig.generics.where_clause.as_ref().unwrap()),
        "where T : Source < Input > , < T as Source < Input > > :: Item : Clone",
    );
}
