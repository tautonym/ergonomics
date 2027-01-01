use super::opaque_support::{file, method};
use super::*;
use quote::ToTokens;

fn result_guard(generated: &syn::File, owner: Type) {
    let build = method(generated, "build");
    let syn::Stmt::Expr(syn::Expr::Call(call), None) = build.block.stmts.last().unwrap() else {
        panic!("fallible completion is a single identity call")
    };
    let expected: syn::Expr = parse_quote!(
        ::core::convert::identity::<::core::result::Result<#owner, _>>
    );
    assert_eq!(call.func.as_ref(), &expected);
    assert_eq!(call.args.len(), 1);
}

#[test]
fn alias_candidates_do_not_depend_on_their_spelling_or_arity() {
    let owner: Type = parse_quote!(Store<T>);
    for output in [
        "Result<Self>",
        "Outcome",
        "crate::api::Outcome<Self>",
        "crate::api::Outcome<E, Self>",
        "Outcome<'a, T, N>",
        "<Self as Factory>::Built",
        "<F as Factory>::Built<Self>",
        "::core::result::Result<Self, E>",
    ] {
        assert!(supported_output(&syn::parse_str(output).unwrap(), &owner));
        let source =
            format!("impl<T> Store<T> {{ #[builder] fn new() -> {output} {{ todo!() }} }}");
        file(&source);
    }
}

#[test]
fn path_candidates_leave_actual_result_identity_to_rust() {
    for output in ["usize", "Option<Self>", "Result<Other, E>", "other::Store"] {
        let source = format!("impl Store {{ #[builder] fn new() -> {output} {{ todo!() }} }}");
        let generated = file(&source);
        let body = method(&generated, "build")
            .block
            .to_token_stream()
            .to_string();
        result_guard(&generated, parse_quote!(Store));
        assert_eq!(body.matches("< Store > :: new").count(), 1);
    }
}

#[test]
fn non_path_outputs_keep_the_constructor_boundary() {
    for output in [
        "()",
        "(Self, usize)",
        "[Self; 2]",
        "&'static Self",
        "fn() -> Self",
        "impl Copy",
    ] {
        let source = format!("impl Store {{ #[builder] fn new() -> {output} {{ todo!() }} }}");
        assert!(error(source.parse().unwrap()).contains("Self or Result<Self, E>"));
    }
}

#[test]
fn direct_owner_outputs_do_not_receive_a_result_guard() {
    for output in ["Self", "crate::Store<T>", "crate::Store::<T>"] {
        let source = format!(
            "impl<T> crate::Store<T> {{ #[builder] fn new(value: T) -> {output} {{ todo!() }} }}"
        );
        let generated = file(&source);
        let body = method(&generated, "build")
            .block
            .to_token_stream()
            .to_string();
        assert!(!body.contains(":: core :: result :: Result"));
        assert!(!body.contains("__ergonomics_result"));
        assert_eq!(body.matches("< crate :: Store < T > > :: new").count(), 1);
    }
}

#[test]
fn explicit_results_also_verify_the_real_result_container() {
    for output in [
        "Result<Self, E>",
        "core::result::Result<Self, E>",
        "custom::Result<Self, E>",
    ] {
        let source = format!("impl Store {{ #[builder] fn new() -> {output} {{ todo!() }} }}");
        let generated = file(&source);
        let body = method(&generated, "build")
            .block
            .to_token_stream()
            .to_string();
        result_guard(&generated, parse_quote!(Store));
        assert_eq!(body.matches("< Store > :: new").count(), 1);
    }
}

#[test]
fn alias_return_type_is_preserved_after_self_substitution() {
    let generated = file(
        "impl<T> crate::Store<T> { #[builder] fn new(value: T) -> api::Outcome<Self> { todo!() } }",
    );
    let build = method(&generated, "build");
    assert_eq!(
        build.sig.output,
        parse_quote!(-> api::Outcome<crate::Store::<T>>)
    );
    assert_eq!(
        method(&generated, "new").sig.output,
        parse_quote!(-> api::Outcome<Self>)
    );
}

#[test]
fn associated_alias_return_keeps_its_qualified_projection() {
    let generated = file("impl<T> Store<T> { #[builder] fn new<F>(value: T) -> <F as Factory<Self>>::Output where F: Factory<Self> { todo!() } }");
    assert_eq!(
        method(&generated, "build").sig.output,
        parse_quote!(-> <F as Factory<Store::<T>>>::Output)
    );
    let body = method(&generated, "build")
        .block
        .to_token_stream()
        .to_string();
    result_guard(&generated, parse_quote!(Store<T>));
    assert_eq!(body.matches("< Store < T > > :: new :: < F >").count(), 1);
}

#[test]
fn fallible_constructor_keeps_body_defaults_and_invocation_order() {
    let source: TokenStream = quote! {
        impl Store {
            #[builder]
            fn new(value: usize, #[builder(default = fallback())] count: usize) -> Outcome {
                record(value, count);
                finish(value, count)
            }
        }
    };
    let original: ItemImpl = syn::parse2(source.clone()).unwrap();
    let generated: syn::File = syn::parse2(expand(TokenStream::new(), source).unwrap()).unwrap();
    let ImplItem::Fn(original) = &original.items[0] else {
        unreachable!()
    };
    assert_eq!(method(&generated, "new").block, original.block);
    let body = method(&generated, "build")
        .block
        .to_token_stream()
        .to_string();
    let default = body.find("fallback ()").unwrap();
    let call = body.find("< Store > :: new").unwrap();
    assert!(default < call);
    assert_eq!(body.matches("< Store > :: new").count(), 1);
    assert!(!body.contains(":: Ok"));
    assert!(!body.contains(":: Err"));
}

#[test]
fn opaque_errors_keep_their_original_completion_boundary() {
    let generated = file("impl Store { #[builder] fn new(value: usize) -> Result<Self, impl core::fmt::Debug> { todo!() } }");
    let build = method(&generated, "build");
    assert!(build.sig.generics.params.is_empty());
    assert!(build.sig.generics.where_clause.is_none());
    let body = build.block.to_token_stream().to_string();
    result_guard(&generated, parse_quote!(Store));
    assert_eq!(body.matches("< Store > :: new").count(), 1);
}

#[test]
fn proof_does_not_introduce_a_local_for_constructor_const_parameter() {
    let generated = file("impl Store { #[builder] fn new<const __ergonomics_result: usize>() -> Outcome { todo!() } }");
    let body = method(&generated, "build")
        .block
        .to_token_stream()
        .to_string();
    assert!(!body.contains("let mut __ergonomics_result"));
    assert!(body.contains("new :: < { __ergonomics_result } >"));
}
