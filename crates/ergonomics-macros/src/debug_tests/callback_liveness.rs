use super::*;

fn witness(source: &str) -> syn::Block {
    let file: syn::File = syn::parse2(expand(syn::parse_str(source).unwrap()).unwrap()).unwrap();
    let item = file
        .items
        .into_iter()
        .rev()
        .find_map(|item| match item {
            syn::Item::Const(item) => Some(item),
            _ => None,
        })
        .expect("one callback witness const");
    let syn::Expr::Block(block) = *item.expr else {
        panic!("scoped witness");
    };
    block.block
}

#[test]
fn only_summary_policies_emit_a_scoped_liveness_witness() {
    for declaration in [
        "struct C<T>(T);",
        "struct C<T>(#[debug(redact)] T);",
        "struct C<T>(#[debug(skip)] T);",
        "struct C<T>(#[debug(omit)] T);",
        "enum C { Unit }",
    ] {
        let file: syn::File =
            syn::parse2(expand(syn::parse_str(declaration).unwrap()).unwrap()).unwrap();
        assert_eq!(file.items.len(), 1, "{declaration}");
    }
    let block = witness("struct C<T>(#[debug(summary = summarize)] T);");
    assert_eq!(block.stmts.len(), 5);
}

#[test]
fn witness_uses_only_typed_borrowed_inputs_and_never_calls_its_method() {
    let block = witness(
        "enum C<T> { Hidden(#[debug(omit)] T), Value { #[debug(summary = summarize)] source: T } }",
    );
    let emitted = quote!(#block).to_string();
    assert!(emitted.contains("| __ergonomics_debug_value0 : & T |"));
    assert!(emitted.contains("let _ = (summarize (__ergonomics_debug_value0) ,)"));
    assert!(emitted.contains(
        "let _ = < Self as __ErgonomicsDebugCallbacks0 > :: __ergonomics_debug_callbacks0"
    ));
    assert!(emitted
        .contains("let _ = < dyn __ErgonomicsDebugCallbacks0 > :: __ergonomics_debug_callbacks0"));
    assert!(!emitted.contains("__ergonomics_debug_callbacks0 (self"));
    for forbidden in [
        "self .", "Hidden", "Value", "source", "allow", "unsafe", ":: std", ":: alloc",
    ] {
        assert!(!emitted.contains(forbidden), "{forbidden}");
    }
}

#[test]
fn witness_preserves_the_exact_debug_generics_and_final_predicates() {
    for source in [
        "struct C<'a, T: ?Sized, const N: usize> where T: View { shown: &'a [u8; N], #[debug(summary = Self::view::<N>)] tail: T }",
        "#[debug(bound(Self: View, T: Policy))] struct C<T>(#[debug(summary = Self::view)] T);",
    ] {
        let debug = expansion(source);
        let block = witness(source);
        let implementations = block
            .stmts
            .iter()
            .filter_map(|statement| match statement {
                syn::Stmt::Item(syn::Item::Impl(implementation)) => Some(implementation),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(implementations.len(), 2);
        for implementation in implementations {
            assert_eq!(implementation.generics, debug.generics);
            assert_eq!(implementation.self_ty, debug.self_ty);
        }
    }
}

#[test]
fn flattened_witness_borrows_only_selected_members_once_per_callback() {
    let block = witness("struct C<T>(#[debug(summary = Self::view, flatten(r#type, count))] T);");
    let emitted = quote!(#block).to_string();
    assert_eq!(emitted.matches("Self :: view (").count(), 1);
    assert!(emitted.contains(
        "let _ = (& __ergonomics_debug_view0 . r#type , & __ergonomics_debug_view0 . count ,)"
    ));
    assert!(!emitted.contains("fmt :: Debug"));
    assert!(!emitted.contains(". field ("));
}

#[test]
fn witness_names_do_not_shadow_user_paths_or_type_parameters() {
    let block = witness(
        "struct C<__ErgonomicsDebugCallbacks0, __ErgonomicsDebugCallbackRoot0, __ERGONOMICS_DEBUG_CALLBACKS0> { #[debug(summary = __ergonomics_debug_value0)] first: __ErgonomicsDebugCallbacks0, #[debug(summary = __ergonomics_debug_callbacks0, flatten(__ergonomics_debug_view0))] second: __ErgonomicsDebugCallbackRoot0, #[debug(omit)] third: __ERGONOMICS_DEBUG_CALLBACKS0 }",
    );
    let emitted = quote!(#block).to_string();
    for expected in [
        "trait __ErgonomicsDebugCallbacks1",
        "trait __ErgonomicsDebugCallbackRoot1",
        "const __ERGONOMICS_DEBUG_CALLBACKS1",
        "fn __ergonomics_debug_callbacks1",
        "| __ergonomics_debug_value1 :",
        "let __ergonomics_debug_view1 =",
    ] {
        assert!(emitted.contains(expected), "{expected}");
    }
}

#[test]
fn runtime_formatting_stays_automatically_derived_with_one_call_per_summary() {
    let implementation = expansion(
        "struct C<T> { #[debug(summary = first)] first: T, #[debug(summary = second, flatten(count))] second: T }",
    );
    assert!(implementation
        .attrs
        .iter()
        .any(|attribute| attribute.path().is_ident("automatically_derived")));
    let emitted = body(&implementation);
    assert_eq!(emitted.matches("first (").count(), 1);
    assert_eq!(emitted.matches("second (").count(), 1);
    assert!(!emitted.contains("Callbacks"));
    assert!(!emitted.contains("CallbackRoot"));
}
