use super::rejected;

#[test]
fn options_are_explicit_and_do_not_accept_implicit_names() {
    for (args, message) in [
        ("extension = OwnerExt", "unknown method option"),
        (
            "name = first, name = second",
            "duplicate method name option",
        ),
        ("name = \"act\"", "expected identifier"),
        ("name = act name = other", "expected `,`"),
        ("name", "expected `=`"),
    ] {
        rejected(args, "fn act(owner: &Owner) {}", message);
    }
}

#[test]
fn only_free_function_items_with_a_named_receiver_are_accepted() {
    rejected("", "struct Owner;", "expects a module-level free function");
    rejected("", "fn act() {}", "requires a first named parameter");
    rejected("", "fn act(&self) {}", "not a self receiver");
}

#[test]
fn unsupported_execution_qualifiers_are_rejected_before_emission() {
    for source in [
        "unsafe fn act(owner: &Owner) {}",
        "extern \"C\" fn act(owner: &Owner) {}",
        "fn act(owner: &Owner, ...) {}",
    ] {
        rejected("", source, "requires a safe Rust function");
    }
}

#[test]
fn patterns_cannot_hide_or_reborrow_forwarded_arguments() {
    for parameters in [
        "_: &Owner",
        "ref owner: Owner",
        "owner @ _: Owner",
        "(owner,): (Owner,)",
        "owner: &Owner, (a, b): (u8, u8)",
        "owner: &Owner, ref mut value: u32",
    ] {
        rejected(
            "",
            &format!("fn act({parameters}) {{}}"),
            "require simple named bindings",
        );
    }
}

#[test]
fn owner_shapes_require_a_concrete_nominal_path() {
    for owner in [
        "<Owner as Trait>::Item",
        "&<Owner as Trait>::Item",
        "&&Owner",
        "&[Owner]",
        "*const Owner",
        "(Owner,)",
        "impl Sized",
        "&dyn Trait",
        "fn()",
    ] {
        rejected(
            "",
            &format!("fn act(owner: {owner}) {{}}"),
            "receiver requires a nominal owner path",
        );
    }
    rejected(
        "",
        "fn act(owner: Self) {}",
        "Self is not a module-level receiver type",
    );
}

#[test]
fn method_type_parameters_cannot_be_promoted_to_owner_implementations() {
    for source in [
        "fn act<T>(owner: T) {}",
        "fn act<T>(owner: &T) {}",
        "fn act<T>(owner: &mut T::Owner) {}",
        "fn act<r#Owner>(owner: Owner) {}",
    ] {
        rejected("", source, "does not support generic receiver owners");
    }
}

#[test]
fn precise_output_capture_lists_are_rejected_recursively() {
    for output in [
        "impl Iterator<Item = u8> + use<>",
        "Option<impl Iterator<Item = u8> + use<>>",
        "(u32, impl Clone + use<>)",
        "&'static (impl Send + Sync + use<>)",
    ] {
        rejected(
            "",
            &format!("fn act(owner: &Owner) -> {output} {{ todo!() }}"),
            "method outputs do not support precise capture bounds",
        );
    }
}

#[test]
fn hidden_or_inferred_signature_types_are_rejected_at_every_site() {
    for source in [
        "fn act(owner: &Owner, value: Option<_>) {}",
        "fn act(owner: &Owner) -> (u32, _) { todo!() }",
        "fn act<T: Iterator<Item = _>>(owner: &Owner) {}",
    ] {
        rejected("", source, "replace _ with a named type");
    }
    for source in [
        "fn act(owner: &Owner, value: payload!()) {}",
        "fn act(owner: &Owner) -> Option<payload!()> { todo!() }",
        "fn act<T: Iterator<Item = payload!()>>(owner: &Owner) {}",
    ] {
        rejected("", source, "do not support type macros");
    }
}

#[test]
fn conditional_and_expectation_attributes_require_separate_policy() {
    for attribute in ["#[cfg(all())]", "#[cfg_attr(all(), inline)]"] {
        for source in [
            format!("{attribute} fn act(owner: &Owner) {{}}"),
            format!("fn act({attribute} owner: &Owner) {{}}"),
            format!("fn act<{attribute} T>(owner: &Owner) {{}}"),
            format!("fn act<{attribute} 'a>(owner: &'a Owner) {{}}"),
            format!("fn act<{attribute} const N: usize>(owner: &Owner) {{}}"),
        ] {
            rejected("", &source, "remaining cfg or cfg_attr attributes");
        }
    }
    for source in [
        "#[expect(dead_code)] fn act(owner: &Owner) {}",
        "fn act(#[expect(unused)] owner: &Owner) {}",
        "fn act<#[expect(unused)] T>(owner: &Owner) {}",
    ] {
        rejected("", source, "does not duplicate #[expect] attributes");
    }
}

#[test]
fn unknown_active_attributes_are_never_duplicated_implicitly() {
    for source in [
        "#[builder] fn act(owner: &Owner) {}",
        "#[other::attribute] fn act(owner: &Owner) {}",
        "fn act(#[other] owner: &Owner) {}",
        "fn act<#[other] T>(owner: &Owner) {}",
        "fn act(#[inline] owner: &Owner) {}",
    ] {
        rejected("", source, "unsupported method attribute");
    }
}
