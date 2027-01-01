use syn::{GenericParam, Generics, ItemFn};

use super::{generated, tokens};

pub(super) fn names(generics: &Generics) -> Vec<String> {
    generics
        .params
        .iter()
        .map(|parameter| match parameter {
            GenericParam::Type(parameter) => parameter.ident.to_string(),
            GenericParam::Const(parameter) => parameter.ident.to_string(),
            GenericParam::Lifetime(parameter) => parameter.lifetime.to_string(),
        })
        .collect()
}

#[test]
fn generic_owner_selection_preserves_the_original_function_verbatim() {
    let source = r#"
        #[doc = "Write once."]
        #[must_use]
        #[allow(unused)]
        pub(crate) fn act<'data, 'call, U, T, const M: usize, const N: usize>(
            mut owner: &'call mut Owner<'data, T, N>, mut input: U,
        ) -> (U, [u8; M]) where T: 'data, U: Clone {
            body(owner, input)
        }
    "#;
    let original: ItemFn = syn::parse_str(source).unwrap();
    let (retained, implementation, method) = generated("name = apply", source);
    assert_eq!(retained, original);
    assert_eq!(method.attrs, original.attrs);
    assert_eq!(method.vis, original.vis);
    assert_eq!(method.sig.output, original.sig.output);
    assert_eq!(names(&implementation.generics), ["'data", "T", "N"]);
    assert_eq!(names(&method.sig.generics), ["'call", "U", "M"]);
    assert_eq!(tokens(&method.sig.inputs[0]), "& 'call mut self");
    assert_eq!(tokens(&method.sig.inputs[1]), "input : U");
    assert_eq!(
        tokens(&implementation.self_ty),
        "Owner < 'data , T , { N } >"
    );
    assert_eq!(method.sig.ident, "apply");
    assert_eq!(
        tokens(&method.block),
        "{ self :: act :: < U , T , { M } , { N } > (self , input) }"
    );
}

#[test]
fn each_receiver_kind_uses_only_the_owner_parameters() {
    for (input, expected) in [
        ("owner: Owner<T>", "self"),
        ("mut owner: Owner<T>", "self"),
        ("owner: &Owner<T>", "& self"),
        ("owner: &mut Owner<T>", "& mut self"),
        ("owner: &'call Owner<T>", "& 'call self"),
    ] {
        let source = format!("fn act<'call, T, U>({input}, value: U) {{}}");
        let (_, implementation, method) = generated("", &source);
        assert_eq!(names(&implementation.generics), ["T"]);
        assert_eq!(names(&method.sig.generics), ["'call", "U"]);
        assert_eq!(tokens(&method.sig.inputs[0]), expected);
        assert_eq!(
            tokens(&method.block),
            "{ self :: act :: < T , U > (self , value) }"
        );
    }
}

#[test]
fn directly_named_owner_arguments_do_not_reorder_function_parameters() {
    let (_, implementation, method) =
        generated("", "fn act<U, const N: usize, T>(owner: Owner<T, N, U>) {}");
    assert_eq!(names(&implementation.generics), ["U", "N", "T"]);
    assert!(method.sig.generics.params.is_empty());
    assert_eq!(tokens(&implementation.self_ty), "Owner < T , { N } , U >");
    assert_eq!(
        tokens(&method.block),
        "{ self :: act :: < U , { N } , T > (self) }"
    );
}

#[test]
fn const_owner_arguments_are_braced_for_each_accepted_spelling() {
    for argument in ["N", "{ N }", "{ (N) }"] {
        let source =
            format!("const fn act<const N: usize>(owner: &Owner<{argument}>) -> usize {{ N }}");
        let (original, implementation, method) = generated("", &source);
        assert!(method.sig.constness.is_some());
        assert_eq!(method.sig.constness, original.sig.constness);
        assert_eq!(tokens(&implementation.self_ty), "Owner < { N } >");
        assert_eq!(tokens(&method.block), "{ self :: act :: < { N } > (self) }");
    }
}

#[test]
fn async_generic_method_awaits_one_call_with_all_original_type_arguments() {
    let (_, implementation, method) = generated("name = r#type",
        "async fn act<U, T, const N: usize>(owner: &Owner<T, N>, input: U) -> Result<U, Error> { todo!() }",
    );
    assert!(method.sig.asyncness.is_some());
    assert_eq!(method.sig.ident.to_string(), "r#type");
    assert_eq!(names(&implementation.generics), ["T", "N"]);
    assert_eq!(names(&method.sig.generics), ["U"]);
    assert_eq!(
        tokens(&method.block),
        "{ self :: act :: < U , T , { N } > (self , input) . await }"
    );
}

#[test]
fn concrete_specializations_introduce_no_owner_generic_parameters() {
    for owner in ["Owner<u8>", "Owner<Vec<u8>>", "Owner<3>", "Owner<'static>"] {
        let source = format!("fn act<U>(owner: &{owner}, input: U) -> U {{ input }}");
        let (_, implementation, method) = generated("", &source);
        assert!(implementation.generics.params.is_empty());
        assert_eq!(names(&method.sig.generics), ["U"]);
        assert_eq!(
            tokens(&method.block),
            "{ self :: act :: < U > (self , input) }"
        );
    }
}

#[test]
fn qualified_owner_and_concrete_names_remain_in_their_namespaces() {
    let (_, implementation, method) = generated(
        "",
        "fn act<T, const N: usize>(owner: &crate::model::Owner<T, crate::N>) -> usize { N }",
    );
    assert_eq!(names(&implementation.generics), ["T"]);
    assert_eq!(names(&method.sig.generics), ["N"]);
    assert_eq!(
        tokens(&implementation.self_ty),
        "crate :: model :: Owner < T , crate :: N >"
    );
}

#[test]
fn owner_parameter_attributes_stay_with_the_parameter_declaration() {
    let (original, implementation, method) = generated("",
        "fn act<#[allow(unused)] T, #[allow(unused)] U>(#[allow(unused)] owner: &Owner<T>, value: U) {}",
    );
    assert_eq!(
        implementation.generics.params[0],
        original.sig.generics.params[0]
    );
    assert_eq!(
        method.sig.generics.params[0],
        original.sig.generics.params[1]
    );
    let syn::FnArg::Receiver(receiver) = &method.sig.inputs[0] else {
        panic!("receiver")
    };
    let syn::FnArg::Typed(parameter) = &original.sig.inputs[0] else {
        panic!("parameter")
    };
    assert_eq!(receiver.attrs, parameter.attrs);
}

#[test]
fn partially_concrete_owner_retains_fixed_arguments_and_selects_direct_parameters() {
    let (_, implementation, method) = generated(
        "",
        "fn act<U, T, const N: usize>(owner: Owner<T, u8, N>, value: U) {}",
    );
    assert_eq!(names(&implementation.generics), ["T", "N"]);
    assert_eq!(names(&method.sig.generics), ["U"]);
    assert_eq!(tokens(&implementation.self_ty), "Owner < T , u8 , { N } >");
    assert_eq!(
        tokens(&method.block),
        "{ self :: act :: < U , T , { N } > (self , value) }"
    );
}
