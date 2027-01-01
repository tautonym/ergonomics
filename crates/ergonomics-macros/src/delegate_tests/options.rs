use super::*;

const SOURCE: &str = "impl Owner { fn run(&self); }";

#[test]
fn target_is_required_and_unknown_or_duplicate_options_fail() {
    for (options, expected) in [
        ("", "requires `to = member`"),
        ("fields = inner", "unknown delegate option"),
        ("to = first, to = second", "duplicate delegate `to`"),
    ] {
        rejected(options, SOURCE, expected);
    }
}

#[test]
fn target_rejects_expressions_and_explicit_self() {
    for options in [
        "to = self.inner",
        "to = inner()",
        "to = inner[0]",
        "to = (inner)",
        "to = inner + other",
        "to = \"inner\"",
        "to = inner::client",
    ] {
        rejected(options, SOURCE, "must be a field member chain");
    }
}

#[test]
fn trailing_commas_and_numeric_member_chains_are_supported() {
    for target in ["inner,", "0,", "0.1,", "inner.0.1,", "r#type.0,"] {
        assert!(expansion(&format!("to = {target}"), SOURCE).is_ok());
    }
}

#[test]
fn only_one_method_helper_is_accepted() {
    rejected(
        "to = inner",
        "impl Owner { #[delegate(method = first)] #[delegate(method = second)] fn value(&self); }",
        "use one #[delegate(...)]",
    );
}

#[test]
fn helper_method_selects_an_identifier_and_rejects_unknown_options() {
    for (helper, expected) in [
        ("field = value", "unknown delegate method option"),
        ("method = \"value\"", "requires an identifier"),
        ("method = Inner::value", "requires an identifier"),
        (
            "method = value, to = other",
            "unknown delegate method option",
        ),
    ] {
        rejected(
            "to = inner",
            &format!("impl Owner {{ #[delegate({helper})] fn value(&self); }}"),
            expected,
        );
    }
}

#[test]
fn helper_on_retained_items_or_generic_parameters_is_rejected() {
    for source in [
        "impl Owner { #[delegate(method = value)] fn local(&self) {} fn run(&self); }",
        "impl Owner { #[delegate(method = value)] const VALUE: u8 = 1; fn run(&self); }",
        "impl<#[delegate(method = value)] T> Owner<T> { fn run(&self); }",
        "impl Owner { fn run<#[delegate(method = value)] T>(&self); }",
        "impl Owner { fn run(&self, #[delegate(method = value)] input: u8); }",
    ] {
        rejected("to = inner", source, "only on a signature-only method");
    }
}

#[test]
fn at_least_one_selected_signature_is_required() {
    for source in ["impl Owner {}", "impl Owner { fn manual(&self) {} }"] {
        rejected(
            "to = inner",
            source,
            "requires at least one signature-only method",
        );
    }
}

#[test]
fn duplicate_names_include_raw_and_authored_methods() {
    for source in [
        "impl Owner { fn value(&self); fn value(&self); }",
        "impl Owner { fn r#value(&self); fn value(&self); }",
        "impl Owner { fn value(&self) {} fn value(&self); }",
    ] {
        rejected("to = inner", source, "defines `value` more than once");
    }
}
