use super::*;

#[test]
fn negative_impls_have_an_explicit_boundary() {
    for source in [
        "impl !Service for Owner {}",
        "impl !Service for Owner { fn run(&self); }",
        "unsafe impl !Service for Owner { fn run(&self); }",
    ] {
        rejected("to = inner", source, "positive trait impl; negative impls");
    }
}

#[test]
fn unsafe_and_default_trait_impl_headers_are_rejected() {
    for source in [
        "unsafe impl Service for Owner { fn run(&self); }",
        "default impl Service for Owner { fn run(&self); }",
    ] {
        rejected(
            "to = inner",
            source,
            "ordinary safe trait impl; unsafe and default impls",
        );
    }
}

#[test]
fn retained_associated_types_cannot_consume_the_method_helper() {
    rejected(
        "to = inner",
        "impl Service for Owner { #[delegate(method = Item)] type Item = u8; fn read(&self) -> Self::Item; }",
        "only on a signature-only method",
    );
}

#[test]
fn trait_impls_still_need_a_selected_signature_and_explicit_items() {
    for source in [
        "impl Service for Owner {}",
        "impl Service for Owner { type Item = u8; const LIMIT: u8 = 1; fn run(&self) {} }",
    ] {
        rejected(
            "to = inner",
            source,
            "requires at least one signature-only method",
        );
    }
    for source in [
        "impl Service for Owner { items!(); fn run(&self); }",
        "impl Service for Owner { default fn run(&self); }",
    ] {
        rejected("to = inner", source, "supports signature-only methods");
    }
}

#[test]
fn selected_trait_signatures_keep_the_existing_receiver_and_safety_boundaries() {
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
        ("unsafe fn run(&self);", "safe Rust methods"),
        ("extern \"C\" fn run(&self);", "safe Rust methods"),
        (
            "unsafe extern \"C\" fn run(&self, ...);",
            "safe Rust methods",
        ),
        ("const async fn run(&self);", "does not support const async"),
    ] {
        rejected(
            "to = inner",
            &format!("impl Service for Owner {{ {signature} }}"),
            expected,
        );
    }
}

#[test]
fn conditional_selected_trait_shapes_are_rejected_without_rewriting_them() {
    for source in [
        "#[cfg(any())] impl Service for Owner { fn run(&self); }",
        "impl Service for Owner { #[cfg(any())] fn run(&self); }",
        "impl Service for Owner { #[cfg_attr(any(), inline)] fn run(&self); }",
        "impl Service for Owner { fn run(&self, #[cfg(any())] value: u8); }",
        "impl<#[cfg(any())] T> Service for Owner<T> { fn run(&self); }",
    ] {
        rejected("to = inner", source, "remaining cfg or cfg_attr");
    }
}
