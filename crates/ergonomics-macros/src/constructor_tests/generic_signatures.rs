use super::{generic_support::*, *};

#[test]
fn generic_entry_keeps_owner_and_method_parameters_separate() {
    let file = generated(quote! {
        impl<'owner, T: ?Sized, const N: usize> crate::Store<&'owner T, N> {
            #[builder]
            pub fn new<'input, U: Copy, const M: usize>(input: &'input [U; M]) -> Self {
                todo!()
            }
        }
    });
    let (implementation, method) = entry(&file);
    assert_eq!(parameters(&implementation.generics), ["'owner", "T", "N"]);
    assert_eq!(parameters(&method.sig.generics), ["'input", "U", "M"]);
    assert_eq!(
        text(&implementation.self_ty),
        text(quote!(crate::Store<&'owner T, N>))
    );
}

#[test]
fn builder_schema_orders_lifetimes_before_all_type_and_const_parameters() {
    let file = generated(quote! {
        impl<'a, T, const N: usize> Store<'a, T, N> {
            #[builder]
            fn new<'b, U, const M: usize>(input: &'b [U; M]) -> Self { todo!() }
        }
    });
    assert_eq!(
        parameters(&schema(&file).generics),
        ["'a", "'b", "T", "N", "U", "M", "__ErgonomicsState"]
    );
}

#[test]
fn constructor_invocation_forwards_only_method_type_and_braced_const_arguments() {
    let file = generated(quote! {
        impl<'a, T> crate::Store<'a, T> {
            #[builder]
            fn new<'b, U, const N: usize>(input: &'b [U; N]) -> Self { todo!() }
        }
    });
    let expected: syn::ExprPath = parse_quote!(<crate::Store<'a, T>>::new::<U, { N }>);
    assert!(text(&file).contains(&text(expected)));
    assert!(!text(&file).contains(&text(quote!(new::<'b))));
}

#[test]
fn lifetime_only_constructor_omits_a_call_turbofish() {
    let file = generated(quote! {
        impl Store {
            #[builder]
            fn new<'a>(input: &'a str) -> Self { todo!() }
        }
    });
    assert_eq!(parameters(&entry(&file).1.sig.generics), ["'a"]);
    assert!(text(&file).contains(&text(quote!(<Store>::new))));
    assert!(!text(&file).contains("new :: <"));
}

#[test]
fn output_only_error_parameter_is_retained_on_the_entry_and_call() {
    let file = generated(quote! {
        impl Store {
            #[builder]
            fn new<E>() -> Result<Self, E> { todo!() }
        }
    });
    assert_eq!(parameters(&entry(&file).1.sig.generics), ["E"]);
    assert!(text(&file).contains(&text(quote!(<Store>::new::<E>))));
}

#[test]
fn zero_input_const_constructor_keeps_its_argument() {
    let file = generated(quote! {
        impl Store {
            #[builder]
            fn new<const N: usize>() -> Self { todo!() }
        }
    });
    assert_eq!(parameters(&entry(&file).1.sig.generics), ["N"]);
    assert!(text(&file).contains(&text(quote!(<Store>::new::<{ N }>))));
}

#[test]
fn helper_type_applications_keep_const_arguments_in_the_value_namespace() {
    let file = generated(quote! {
        impl<const N: usize> Store<N> {
            #[builder]
            fn new<const M: usize>(input: [u8; M]) -> Self { todo!() }
        }
    });
    assert!(text(&entry(&file).1.sig.output).contains("StoreBuilder < { N } , { M } ,"));
    let output = text(&file);
    assert!(!output.contains("StoreBuilder < N , M ,"));
}

#[test]
fn anonymous_inputs_and_method_generics_share_one_constructor() {
    let file = generated(quote! {
        impl Store {
            #[builder]
            fn new<T>(value: impl Into<T>) -> Self { todo!() }
        }
    });
    assert_eq!(parameters(&entry(&file).1.sig.generics), ["T"]);
    assert!(text(&file).contains(&text(quote!(<Store>::new::<T>))));
}

#[test]
fn associated_and_higher_ranked_bounds_parse_on_method_parameters() {
    generated(quote! {
        impl<T: Source> Store<T> {
            #[builder]
            fn new<U: Source<Item = <T as Source>::Item>, F>(input: U, view: F) -> Self
            where F: for<'a> Fn(&'a T) -> &'a T {
                todo!()
            }
        }
    });
}
