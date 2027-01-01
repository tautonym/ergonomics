use super::*;

#[test]
fn authored_docs_and_supported_attributes_are_retained_once() {
    let output = method(
        r#"impl Owner {
        /// Public documentation.
        #[must_use = "observe"]
        #[deprecated(note = "legacy")]
        #[inline]
        #[cold]
        #[allow(unused)]
        #[expect(dead_code)]
        #[track_caller]
        pub(crate) fn run(&self) -> u8;
    }"#,
    );
    assert_eq!(output.attrs.len(), 8);
    assert_eq!(compact(&output.vis), "pub(crate)");
    assert_eq!(compact(output.block), "{self.inner.run()}");
}

#[test]
fn lint_expectations_remain_on_the_original_impl_and_parameter() {
    let source =
        "#[expect(dead_code)] impl<T> Owner<T> { fn run(&self, #[allow(unused)] value: T); }";
    let original: ItemImpl = syn::parse_str(source).unwrap();
    let output = implementation("to = inner", source);
    assert_eq!(output.attrs, original.attrs);
    let ImplItem::Fn(method) = &output.items[0] else {
        panic!("method")
    };
    let syn::FnArg::Typed(argument) = &method.sig.inputs[1] else {
        panic!("argument")
    };
    assert_eq!(argument.attrs.len(), 1);
}

#[test]
fn remaining_conditionals_on_selected_shapes_are_rejected() {
    for source in [
        "#[cfg(any())] impl Owner { fn run(&self); }",
        "impl Owner { #[cfg(any())] fn run(&self); }",
        "impl Owner { #[cfg_attr(any(), inline)] fn run(&self); }",
        "impl Owner { fn run(#[cfg(any())] &self); }",
        "impl Owner { fn run(&self, #[cfg(any())] value: u8); }",
        "impl<#[cfg(any())] T> Owner<T> { fn run(&self); }",
        "impl Owner { fn run<#[cfg(any())] T>(&self); }",
    ] {
        rejected("to = inner", source, "remaining cfg or cfg_attr");
    }
}

#[test]
fn unknown_active_attributes_on_generated_items_are_not_guessed() {
    for source in [
        "#[custom] impl Owner { fn run(&self); }",
        "impl Owner { #[custom] fn run(&self); }",
        "impl Owner { fn run(&self, #[custom] value: u8); }",
    ] {
        rejected("to = inner", source, "unsupported delegate attribute");
    }
}

#[test]
fn async_track_caller_is_rejected_without_silently_dropping_it() {
    rejected(
        "to = inner",
        "impl Owner { #[track_caller] async fn run(&self); }",
        "does not support track_caller on async",
    );
}
