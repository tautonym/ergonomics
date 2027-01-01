use super::*;

#[test]
fn emits_only_one_borrowed_inherent_method() {
    let file = generated(quote! {
        #[validate(error = Failure)]
        pub struct Record { #[validate(positive)] count: usize }
    });
    let selected = method(&file);
    assert_eq!(selected.sig.ident, "validate");
    assert_eq!(selected.vis.to_token_stream().to_string(), "pub");
    assert_eq!(selected.sig.inputs.to_token_stream().to_string(), "& self");
    assert_eq!(
        selected.sig.output.to_token_stream().to_string(),
        "-> :: core :: result :: Result < () , Failure >"
    );
    assert!(selected.sig.generics.where_clause.is_none());
    let body = selected.block.to_token_stream().to_string();
    assert!(body.contains("(positive) (& self . count)"), "{body}");
    assert!(!body.contains('?'));
    assert!(!body.contains("From"));
}

#[test]
fn field_checks_precede_record_checks_in_declared_order() {
    let file = generated(quote! {
        #[validate(check(owner_first, owner_last), error = E)]
        struct Record {
            #[validate(first, again)] a: u8,
            unselected: bool,
            #[validate(second)] b: u8,
        }
    });
    let body = method(&file).block.to_token_stream().to_string();
    let positions = [
        "(first)",
        "(again)",
        "(second)",
        "(owner_first)",
        "(owner_last)",
    ]
    .map(|name| body.find(name).expect("callback"));
    assert!(positions.windows(2).all(|pair| pair[0] < pair[1]));
    assert!(!body.contains("unselected"));
}

#[test]
fn repeat_callbacks_remain_distinct_calls() {
    let file = generated(quote! {
        #[validate(error = E, check(check, check))]
        struct Record { #[validate(check, check)] value: u8 }
    });
    let body = method(&file).block.to_token_stream().to_string();
    assert_eq!(body.matches("(check)").count(), 4);
    assert_eq!(body.matches("match ").count(), 4);
}

#[test]
fn preserves_generics_bounds_and_borrowed_error_types() {
    let input = quote! {
        #[validate(error = Issue<'_>, check(Self::check))]
        struct Record<'a, T: ?Sized, const N: usize>
        where T: Rule<'a> {
            value: &'a T,
            #[validate(check::<N>)] bytes: [u8; N],
        }
    };
    let declaration: syn::DeriveInput = syn::parse2(input.clone()).unwrap();
    let file = generated(input);
    let syn::Item::Impl(owner) = &file.items[0] else {
        panic!("impl");
    };
    assert_eq!(
        owner.generics.to_token_stream().to_string(),
        declaration.generics.to_token_stream().to_string()
    );
    assert_eq!(
        owner.generics.where_clause.to_token_stream().to_string(),
        declaration
            .generics
            .where_clause
            .to_token_stream()
            .to_string()
    );
    assert!(method(&file).sig.generics.where_clause.is_none());
    let output = method(&file).to_token_stream().to_string();
    assert!(output.contains("Issue < '_ >"), "{output}");
    assert!(output.contains("(Self :: check) (self)"), "{output}");
    assert!(!output.contains("Sized"));
    assert!(!output.contains("automatically_derived"));
    assert!(!output.contains("allow"));
}

#[test]
fn retains_tuple_positions_above_nine_and_empty_struct_forms() {
    let file = generated(quote! {
        #[validate(error = E)]
        struct Record(u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, u8, #[validate(last)] u8);
    });
    let body = method(&file).block.to_token_stream().to_string();
    assert!(body.contains("(last) (& self . 12)"), "{body}");
    for declaration in [
        quote!(
            struct Record;
        ),
        quote!(
            struct Record {}
        ),
        quote!(
            struct Record();
        ),
    ] {
        let file = generated(quote!(#[validate(error = E, check(check))] #declaration));
        assert!(method(&file)
            .block
            .to_token_stream()
            .to_string()
            .contains("(check) (self)"));
    }
}

#[test]
fn keeps_original_scope_for_qualified_paths_and_type_macros() {
    let file = generated(quote! {
        #[validate(error = issue!(), check(<Self as Rules<kind!()>>::check::<T>))]
        struct Record<T> {
            #[validate(Self::check, rules::check::<T>)] value: T,
        }
    });
    let output = method(&file).to_token_stream().to_string();
    assert!(output.contains("issue ! ()"), "{output}");
    assert!(
        output.contains("< Self as Rules < kind ! () > > :: check :: < T >"),
        "{output}"
    );
    assert!(
        output.contains("(Self :: check) (& self . value)"),
        "{output}"
    );
}

#[test]
fn generated_error_binding_avoids_identifiers_from_the_input() {
    let file = generated(quote! {
        #[validate(error = E, check(check))]
        struct Record<const __ergonomics_validation_error: usize>;
    });
    let body = method(&file).block.to_token_stream().to_string();
    assert!(
        body.contains("Err (__ergonomics_validation_error_0)"),
        "{body}"
    );
}
