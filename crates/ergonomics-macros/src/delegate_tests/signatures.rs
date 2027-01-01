use super::*;

#[test]
fn ordinary_safe_impl_boundaries_are_preserved() {
    for (source, expected) in [
        ("struct Owner;", "expects an inherent impl"),
        (
            "unsafe impl Owner { fn run(&self); }",
            "ordinary safe inherent impl",
        ),
    ] {
        rejected("to = inner", source, expected);
    }
    assert!(expansion("to = inner", "impl Trait for Owner { fn run(&self); }").is_ok());
}

#[test]
fn selected_methods_need_a_supported_receiver() {
    for (signature, expected) in [
        ("fn create();", "requires a self receiver"),
        (
            "fn take(self: Box<Self>);",
            "borrowed Pin receiver with #[delegate(project = path)]",
        ),
        (
            "fn poll(self: Pin<&mut Self>);",
            "pinned delegate receivers require #[delegate(project = path)]",
        ),
        ("fn take(self: Self);", "borrowed Pin receiver"),
    ] {
        rejected(
            "to = inner",
            &format!("impl Owner {{ {signature} }}"),
            expected,
        );
    }
}

#[test]
fn unsafe_extern_and_variadic_selected_declarations_are_rejected() {
    for signature in [
        "unsafe fn run(&self);",
        "extern \"C\" fn run(&self);",
        "unsafe extern \"C\" fn run(&self, ...);",
    ] {
        rejected(
            "to = inner",
            &format!("impl Owner {{ {signature} }}"),
            "safe Rust methods",
        );
    }
}

#[test]
fn arguments_need_owned_names_to_forward() {
    for (pattern, expected) in [
        ("_", "simple named bindings"),
        ("(first, second)", "simple named bindings"),
        ("ref value", "ref and subpatterns"),
        ("ref mut value", "ref and subpatterns"),
        ("value @ _", "ref and subpatterns"),
    ] {
        rejected(
            "to = inner",
            &format!("impl Owner {{ fn run(&self, {pattern}: Pair); }}"),
            expected,
        );
    }
}

#[test]
fn unsupported_impl_items_do_not_disappear() {
    for source in [
        "impl Owner { type Output = u8; fn run(&self); }",
        "impl Owner { methods!(); fn run(&self); }",
    ] {
        rejected("to = inner", source, "supports signature-only methods");
    }
}

#[test]
fn const_async_has_an_explicit_boundary() {
    rejected(
        "to = inner",
        "impl Owner { const async fn run(&self); }",
        "does not support const async",
    );
}
