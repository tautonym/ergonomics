use super::generic_emission::names;
use super::{generated, tokens};

#[test]
fn owner_lifetime_matching_accepts_both_raw_and_ordinary_spellings() {
    for (declaration, argument) in [("'r#data", "'data"), ("'data", "'r#data")] {
        let source = format!(
            "fn act<{declaration}>(owner: Owner<{argument}>) -> &{argument} str {{ owner.0 }}"
        );
        let (original, implementation, method) = generated("", &source);
        assert_eq!(names(&implementation.generics), [declaration]);
        assert!(method.sig.generics.params.is_empty());
        assert_eq!(
            tokens(&implementation.self_ty),
            format!("Owner < {argument} >")
        );
        assert_eq!(method.sig.output, original.sig.output);
        assert_eq!(tokens(&method.block), "{ self :: act (self) }");
    }
}

#[test]
fn raw_receiver_lifetime_dependencies_stay_on_the_method_for_both_bound_forms() {
    for (declaration, reference) in [("'r#call", "'call"), ("'call", "'r#call")] {
        for inline in [false, true] {
            let (parameter, predicate) = if inline {
                (format!("T: {reference}"), String::new())
            } else {
                (String::from("T"), format!("where T: {reference}"))
            };
            let source = format!(
                "fn act<{declaration}, {parameter}>(owner: &{reference} Owner<T>) -> &{reference} T {predicate} {{ &owner.0 }}"
            );
            let (_, implementation, method) = generated("", &source);
            assert_eq!(names(&implementation.generics), ["T"]);
            assert_eq!(tokens(&implementation.generics.params[0]), "T");
            assert!(implementation.generics.where_clause.is_none());
            assert_eq!(names(&method.sig.generics), [declaration]);
            assert_eq!(tokens(&method.sig.inputs[0]), format!("& {reference} self"));
            assert_eq!(
                tokens(method.sig.generics.where_clause.as_ref().unwrap()),
                format!("where T : {reference}")
            );
        }
    }
}

#[test]
fn raw_lifetime_cross_bounds_are_not_mistaken_for_owner_only_obligations() {
    for (source, owner, method_parameter, predicate) in [
        (
            "fn act<'r#data: 'call, 'r#call>(owner: Owner<'data>, label: &'call str) -> &'call str { label }",
            "'r#data", "'r#call", "where 'r#data : 'call",
        ),
        (
            "fn act<'data: 'r#call, 'call>(owner: Owner<'r#data>, label: &'r#call str) -> &'r#call str { label }",
            "'data", "'call", "where 'data : 'r#call",
        ),
        (
            "fn act<'data, 'call>(owner: Owner<'r#data>, label: &'r#call str) -> &'r#call str where 'r#data: 'r#call { label }",
            "'data", "'call", "where 'r#data : 'r#call",
        ),
    ] {
        let (_, implementation, method) = generated("", source);
        assert_eq!(names(&implementation.generics), [owner]);
        assert_eq!(tokens(&implementation.generics.params[0]), owner);
        assert!(implementation.generics.where_clause.is_none());
        assert_eq!(names(&method.sig.generics), [method_parameter]);
        assert_eq!(tokens(method.sig.generics.where_clause.as_ref().unwrap()), predicate);
    }
}
