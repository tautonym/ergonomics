use super::*;

#[test]
fn the_bridge_flag_is_unique_and_has_no_arguments() {
    for (source, expected) in [
        (
            "#[default(builder, builder)] struct Options {}",
            "duplicate default builder option",
        ),
        (
            "#[default(builder = true)] struct Options {}",
            "builder is a flag",
        ),
        (
            "#[default(builder())] struct Options {}",
            "builder is a flag",
        ),
    ] {
        assert!(error(source).contains(expected), "{source}");
    }
}

#[test]
fn the_bridge_requires_a_named_record() {
    for source in [
        "#[default(builder)] struct Tuple(u8);",
        "#[default(builder)] struct Unit;",
        "#[default(builder)] enum Choice { #[default] First }",
    ] {
        assert!(
            error(source).contains("named-field structs only"),
            "{source}"
        );
    }
}

#[test]
fn conflicting_policies_and_invalid_builder_metadata_are_rejected() {
    for (source, expected) in [
        (
            "#[default(builder)] struct Options { #[default(3)] #[builder(default = 5)] value: u8 }",
            "declare one default policy",
        ),
        (
            "#[default(builder)] struct Options { #[default(3)] #[builder(default)] value: u8 }",
            "declare one default policy",
        ),
        (
            "#[default(builder)] struct Options { #[builder(default, required)] value: u8 }",
            "required and default cannot be combined",
        ),
        (
            "#[default(builder)] struct Options { #[builder(default, default = 3)] value: u8 }",
            "duplicate builder default",
        ),
        (
            "#[default(builder)] struct Options { #[builder(unrecognized)] value: u8 }",
            "unknown builder option",
        ),
    ] {
        assert!(error(source).contains(expected), "{source}");
    }
}

#[test]
fn macros_are_rejected_even_without_visible_self_tokens() {
    for source in [
        "#[default(builder)] struct Options { #[builder(default = hidden!())] value: u8 }",
        "#[default(builder)] struct Options { #[builder(default = factory(hidden!()))] value: u8 }",
        "#[default(builder)] struct Options { #[builder(default = { macro_rules! hidden { () => { 3 } } hidden!() })] value: u8 }",
        "#[default(builder)] struct Options { #[builder(default = { fn local() -> u8 { hidden!() } local() })] value: u8 }",
    ] {
        assert!(error(source).contains("macros in expressions"), "{source}");
    }
}

#[test]
fn expression_and_nested_item_attributes_are_rejected() {
    for source in [
        "#[default(builder)] struct Options { #[builder(default = { #[allow(unused)] let value = 3; value })] value: u8 }",
        "#[default(builder)] struct Options { #[builder(default = { #[derive(Clone)] struct Local; 3 })] value: u8 }",
    ] {
        assert!(error(source).contains("attributes in expressions"), "{source}");
    }
}

#[test]
fn selected_field_types_cannot_hide_owner_dependent_expansion() {
    for source in [
        "#[default(builder)] struct Options { #[builder(default)] value: hidden!() }",
        "#[default(builder)] struct Options { #[builder(default = factory())] value: Wrapper<hidden!()> }",
        "#[default(builder)] struct Options { #[builder(default = factory())] value: fn(#[allow(unused)] u8) }",
        "#[default(builder)] struct Options { #[builder(default)] value: [u8; { #[allow(unused)] let count = 1; count }] }",
    ] {
        assert!(error(source).contains("in field types"), "{source}");
    }
}

#[test]
fn a_free_builder_receiver_cannot_cross_into_default() {
    for source in [
        "#[default(builder)] struct Options { #[builder(default = self.value)] value: u8 }",
        "#[default(builder)] struct Options { #[builder(default = (|| self.value)())] value: u8 }",
    ] {
        assert!(error(source).contains("Builder receiver self"), "{source}");
    }
}

#[test]
fn shared_field_types_reject_uninspectable_token_bodies() {
    let mut input: DeriveInput = ::syn::parse_quote! {
        #[default(builder)]
        struct Options { #[builder(default)] value: u8 }
    };
    let Data::Struct(data) = &mut input.data else {
        unreachable!()
    };
    let field = data.fields.iter_mut().next().unwrap();
    field.ty = syn::Type::Verbatim(quote!(uninspectable));
    assert!(expand(input)
        .unwrap_err()
        .to_string()
        .contains("opaque syntax in field types"));
}

#[test]
fn nonempty_opaque_items_inside_expressions_are_rejected() {
    let source = "#[default(builder)] struct Options { #[builder(default = { unsafe extern \"C\" { safe static SHARED: u8; } 3 })] value: u8 }";
    assert!(error(source).contains("opaque syntax in expressions"));
}
