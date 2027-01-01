use super::rejected;

#[test]
fn only_ordinary_inherent_impls_with_selected_methods_are_accepted() {
    for (source, message) in [
        ("struct Owner;", "expects an inherent impl"),
        (
            "impl Trait for Owner { fn value(&self) -> u32; }",
            "not a trait impl",
        ),
        (
            "unsafe impl Owner { fn value(&self) -> u32; }",
            "ordinary safe inherent impl",
        ),
        ("impl Owner {}", "at least one signature-only method"),
        (
            "impl Owner { fn value(&self) -> u32 { 1 } }",
            "at least one signature-only method",
        ),
        (
            "impl Owner { type Item = u32; fn value(&self) -> u32; }",
            "supports signature-only methods",
        ),
        (
            "impl Owner { methods!(); fn value(&self) -> u32; }",
            "supports signature-only methods",
        ),
    ] {
        rejected("fields = inner, copy", source, message);
    }
}

#[test]
fn receivers_and_argument_lists_are_deliberately_narrow() {
    for (method, message) in [
        ("fn value() -> u32;", "exactly one self receiver"),
        ("fn value(owner: &Self) -> u32;", "requires a self receiver"),
        ("fn value(&self, extra: u32) -> u32;", "no other arguments"),
        ("fn value(&mut self) -> u32;", "typed and mutable receivers"),
        ("fn value(mut self) -> u32;", "typed and mutable receivers"),
        (
            "fn value(self: &Self) -> u32;",
            "typed and mutable receivers",
        ),
        (
            "fn value(self: Box<Self>) -> u32;",
            "typed and mutable receivers",
        ),
    ] {
        rejected(
            "fields = inner, copy",
            &format!("impl Owner {{ {method} }}"),
            message,
        );
    }
}

#[test]
fn non_const_function_qualifiers_are_not_silently_reinterpreted() {
    for method in [
        "async fn value(&self) -> u32;",
        "unsafe fn value(&self) -> u32;",
        "extern \"C\" fn value(&self) -> u32;",
        "extern \"C\" fn value(&self, ...) -> u32;",
    ] {
        rejected(
            "fields = inner, copy",
            &format!("impl Owner {{ {method} }}"),
            "safe synchronous Rust methods",
        );
    }
}

#[test]
fn output_types_are_explicit_even_when_nested() {
    rejected(
        "fields = inner, copy",
        "impl Owner { fn value(&self); }",
        "explicit return type",
    );
    for output in [
        "impl Copy",
        "&impl Copy",
        "(u32, impl Copy)",
        "Option<impl Copy>",
    ] {
        rejected(
            "fields = inner, copy",
            &format!("impl Owner {{ fn value(&self) -> {output}; }}"),
            "opaque `impl Trait` return types",
        );
    }
    for output in ["_", "&_", "(u32, _)", "Option<_>", "fn() -> _"] {
        rejected(
            "fields = inner, copy",
            &format!("impl Owner {{ fn value(&self) -> {output}; }}"),
            "inferred `_` return types",
        );
    }
}

#[test]
fn borrow_policy_requires_a_shared_receiver_and_return_reference() {
    for (method, message) in [
        (
            "fn value(self) -> &'static str;",
            "borrow forwarding requires an `&self` receiver",
        ),
        ("fn value(&self) -> str;", "shared-reference return type"),
        (
            "fn value(&self) -> &mut str;",
            "shared-reference return type",
        ),
        (
            "fn value(&self) -> Option<&str>;",
            "shared-reference return type",
        ),
    ] {
        rejected(
            "fields = inner, borrow",
            &format!("impl Owner {{ {method} }}"),
            message,
        );
    }
}
