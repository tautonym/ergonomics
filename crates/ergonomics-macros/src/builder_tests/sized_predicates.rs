use super::*;

fn builder_predicates(input: DeriveInput) -> Vec<syn::WherePredicate> {
    let file = syn::parse2::<syn::File>(expand(input).unwrap()).unwrap();
    let builder = file
        .items
        .into_iter()
        .find_map(|item| match item {
            syn::Item::Struct(item) if item.ident == "RequestBuilder" => Some(item),
            _ => None,
        })
        .expect("generated builder declaration");
    builder
        .generics
        .where_clause
        .unwrap()
        .predicates
        .into_iter()
        .collect()
}

#[test]
fn repeated_plain_types_share_only_inferred_predicates_in_declaration_order() {
    let input = parse_quote! {
        struct Request<'a, 'b, T, U: ?Sized, F>
        where
            T: Clone,
            F: Family,
            T: Clone,
            T: ::core::marker::Sized,
            'b: 'a,
        {
            value: T,
            borrowed: &'a U,
            projected: F::Item,
            value_again: T,
            borrowed_again: &'a U,
            projected_again: F::Item,
            other_lifetime: &'b U,
            qualified: <F as Family>::Item,
            qualified_again: <F as Family>::Item,
            alias: Alias,
            qualified_alias: crate::Alias,
            parenthesized: (T),
            parenthesized_again: (T),
        }
    };
    let expected: syn::WhereClause = parse_quote! {
        where
            T: Clone,
            F: Family,
            T: Clone,
            T: ::core::marker::Sized,
            'b: 'a,
            T: ::core::marker::Sized,
            &'a U: ::core::marker::Sized,
            F::Item: ::core::marker::Sized,
            &'b U: ::core::marker::Sized,
            <F as Family>::Item: ::core::marker::Sized,
            Alias: ::core::marker::Sized,
            crate::Alias: ::core::marker::Sized,
            (T): ::core::marker::Sized,
    };

    assert_eq!(
        builder_predicates(input),
        expected.predicates.into_iter().collect::<Vec<_>>()
    );
}

#[test]
fn macro_fragments_and_const_dependent_types_keep_independent_predicates() {
    let mut input: DeriveInput = parse_quote! {
        struct Request<T, const N: usize> {
            optional: Option<T>,
            optional_again: Option<T>,
            array: [u8; N],
            array_again: [u8; N],
            const_argument: Wrapper<N>,
            const_argument_again: Wrapper<N>,
            expanded: make_type!(),
            expanded_again: make_type!(),
            grouped: T,
            grouped_again: T,
        }
    };
    // A forwarded macro type fragment can retain an invisible token group.
    // Its spelling alone does not establish that another fragment is the same type.
    let grouped = Type::Group(syn::TypeGroup {
        group_token: Default::default(),
        elem: Box::new(parse_quote!(T)),
    });
    let Data::Struct(data) = &mut input.data else {
        unreachable!();
    };
    for field in data.fields.iter_mut().skip(8) {
        field.ty = grouped.clone();
    }
    let mut expected: syn::WhereClause = parse_quote! {
        where
            Option<T>: ::core::marker::Sized,
            Option<T>: ::core::marker::Sized,
            [u8; N]: ::core::marker::Sized,
            [u8; N]: ::core::marker::Sized,
            Wrapper<N>: ::core::marker::Sized,
            Wrapper<N>: ::core::marker::Sized,
            make_type!(): ::core::marker::Sized,
            make_type!(): ::core::marker::Sized,
    };
    expected
        .predicates
        .push(parse_quote!(#grouped: ::core::marker::Sized));
    expected
        .predicates
        .push(parse_quote!(#grouped: ::core::marker::Sized));

    assert_eq!(
        builder_predicates(input),
        expected.predicates.into_iter().collect::<Vec<_>>()
    );
}
