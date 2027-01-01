use super::*;

#[test]
fn opaque_outputs_keep_exact_required_states_without_new_capture_parameters() {
    let outputs = [
        (
            crate::function::expand(
                TokenStream::new(),
                quote!(
                    fn display<'a>(input: &'a str) -> impl ::core::fmt::Display {
                        input.len()
                    }
                ),
            )
            .unwrap(),
            "call",
        ),
        (
            crate::constructor::expand(
                TokenStream::new(),
                quote!(
                    impl<'a> Checked {
                        #[builder]
                        fn new(input: &'a str) -> Result<Self, impl ::core::fmt::Display> {
                            Ok::<_, usize>(Self)
                        }
                    }
                ),
            )
            .unwrap(),
            "build",
        ),
    ];
    for (output, completion) in outputs {
        let file = syn::parse2::<syn::File>(output.clone()).unwrap();
        let (implementation, method) = finalizer(&file, completion);
        assert_eq!(implementation.generics.type_params().count(), 0);
        let self_ty = &implementation.self_ty;
        assert!(quote!(#self_ty).to_string().contains("Set < & 'a str >"));
        assert!(method.sig.generics.where_clause.is_none());
        assert!(!output.to_string().contains("__required_private"));
    }

    for source in [
        "impl ::core::fmt::Display",
        "Result<Owner, impl ::core::fmt::Display>",
        "(usize, [output!(); 2])",
        "Result<Owner, (usize, output!())>",
    ] {
        assert!(
            output_is_opaque(&syn::parse_str(source).unwrap()),
            "{source}"
        );
    }
    for source in [
        "Owner",
        "Result<Owner, Error>",
        "for<'a> fn(&'a str) -> &'a str",
    ] {
        assert!(
            !output_is_opaque(&syn::parse_str(source).unwrap()),
            "{source}"
        );
    }
}
