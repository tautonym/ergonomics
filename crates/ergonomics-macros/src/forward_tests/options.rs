use super::rejected;

const OWNER: &str = "impl Owner { fn value(&self) -> u32; }";

#[test]
fn explicit_target_and_one_policy_are_required() {
    for (args, message) in [
        ("", "requires `fields = member`"),
        ("copy", "requires `fields = member`"),
        ("fields = inner", "requires an explicit `borrow` or `copy`"),
        (
            "fields = inner, copy, fields = other",
            "duplicate forward `fields`",
        ),
        (
            "fields = inner, copy, copy",
            "duplicate forward mode `copy`",
        ),
        (
            "fields = inner, borrow, borrow",
            "duplicate forward mode `borrow`",
        ),
        ("fields = inner, copy, borrow", "modes cannot be combined"),
        ("fields = inner, clone", "unknown forward option"),
        ("fields = inner, copy = true", "`copy` is a flag"),
        ("fields = inner, borrow()", "`borrow` is a flag"),
    ] {
        rejected(args, OWNER, message);
    }
}

#[test]
fn targets_are_member_chains_without_calls_indexing_or_expressions() {
    for path in [
        "",
        "self.inner",
        "inner()",
        "inner[0]",
        "inner + other",
        "&inner",
        "(inner)",
        "inner::value",
        "inner.1u8",
        "inner.",
    ] {
        rejected(
            &format!("fields = {path}, copy"),
            OWNER,
            "must be a field member chain",
        );
    }
}

#[test]
fn aliases_select_one_leaf_and_are_removed_only_from_declarations() {
    for (attributes, message) in [
        (
            "#[forward(name = value)]",
            "method helper is #[forward(field = member)]",
        ),
        (
            "#[forward(field = inner.value)]",
            "select exactly one leaf field",
        ),
        (
            "#[forward(field = value, field = other)]",
            "select exactly one leaf field",
        ),
        (
            "#[forward(field = value)] #[forward(field = other)]",
            "use one #[forward(field = member)]",
        ),
    ] {
        rejected(
            "fields = inner, copy",
            &format!("impl Owner {{ {attributes} fn renamed(&self) -> u32; }}"),
            message,
        );
    }
    rejected(
        "fields = inner, copy",
        "impl Owner { #[forward(field = value)] fn manual(&self) -> u32 { 3 } fn value(&self) -> u32; }",
        "only on a signature-only method",
    );
    rejected(
        "fields = inner, copy",
        "impl Owner { #[forward(field = value)] const LIMIT: u32 = 3; fn value(&self) -> u32; }",
        "only on a signature-only method",
    );
}

#[test]
fn remaining_conditionals_on_selected_surfaces_have_a_focused_boundary() {
    for source in [
        "#[cfg(any())] impl Owner { fn value(&self) -> u32; }",
        "#[cfg_attr(any(), allow(dead_code))] impl Owner { fn value(&self) -> u32; }",
        "impl Owner { #[cfg(any())] fn value(&self) -> u32; }",
        "impl Owner { #[cfg_attr(any(), inline)] fn value(&self) -> u32; }",
        "impl Owner { fn value(#[cfg(any())] &self) -> u32; }",
    ] {
        rejected(
            "fields = inner, copy",
            source,
            "conditional attributes remaining",
        );
    }
}
