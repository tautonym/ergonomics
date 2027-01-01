use super::*;

#[test]
fn rejects_conditional_signatures_and_generic_attributes() {
    for item in [
        quote! { #[cfg(any())] impl Worker { #[builder] fn read(&self) {} } },
        quote! { impl Worker { #[builder] #[cfg(any())] fn read(&self) {} } },
        quote! { impl Worker { #[builder] fn read(&self, #[cfg(any())] value: usize) {} } },
        quote! { impl Worker { #[builder] fn read<#[cfg(any())] T>(&self) {} } },
    ] {
        assert!(rejection(item).contains("remaining cfg or cfg_attr"));
    }
}

#[test]
fn rejects_expect_and_unknown_active_attributes() {
    assert!(rejection(
        quote! { impl Worker { #[builder] #[expect(dead_code)] fn read(&self) {} } }
    )
    .contains("do not duplicate #[expect]"));
    assert!(
        rejection(quote! { impl Worker { #[builder] #[transform] fn read(&self) {} } })
            .contains("unsupported method builder attribute")
    );
}

#[test]
fn forwards_must_use_and_synchronous_caller_tracking() {
    let generated = file(quote! {
        impl Worker {
            #[builder] #[must_use = "retain the count"] #[track_caller]
            pub fn read(&self) -> usize { 1 }
        }
    });
    let call = method(&generated, "call");
    for expected in ["must_use", "track_caller"] {
        assert!(call
            .attrs
            .iter()
            .any(|attribute| attribute.path().is_ident(expected)));
    }
}

#[test]
fn async_caller_tracking_is_rejected() {
    assert!(rejection(quote! {
        impl Worker { #[builder] #[track_caller] pub async fn read(&self) {} }
    })
    .contains("do not support track_caller on async"));
}

#[test]
fn preserves_unselected_active_attributes_and_local_default_items() {
    let generated = file(quote! {
        impl Worker {
            #[builder]
            fn read(&self, #[builder(default = { struct Value; impl Value { fn get(&self) -> u8 { 1 } } Value.get() })] count: u8) {}
            #[instrument] fn authored(&self) {}
        }
    });
    assert!(method(&generated, "authored")
        .attrs
        .iter()
        .any(|attribute| attribute.path().is_ident("instrument")));
}

#[test]
fn ordinary_method_does_not_lower_deprecation_lint_policy() {
    let generated = expansion(quote! {
        #[forbid(deprecated)]
        impl Worker { #[builder] fn read(&self) {} }
    })
    .to_string();
    assert!(!generated.contains("allow (deprecated)"));
}

#[test]
fn method_missing_input_bounds_do_not_require_the_tool_prelude() {
    let generated = expansion(quote! {
        impl Worker { #[builder] fn read(&self, count: usize) {} }
    })
    .to_string();
    assert!(!generated.contains("diagnostic :: on_unimplemented"));
    assert!(
        generated.contains("pub trait Required_count < T > : __required_private :: Sealed < T >")
    );
    assert!(generated.contains("Required_count < usize >"));
}
