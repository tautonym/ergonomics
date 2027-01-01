use super::*;

#[test]
fn all_struct_and_variant_shapes_expand_to_parseable_impls() {
    for source in [
        "#[display(\"unit\")] struct Unit;",
        "#[display(\"empty\")] struct Empty();",
        "#[display(\"empty\")] struct Empty {}",
        "#[display(\"{name}: {count:04x}\")] struct Record { name: String, count: u8 }",
        "#[display(\"{1} / {0:?}\")] struct Pair<T, U>(T, U);",
        "#[display(transparent)] struct Wrapper<T>(T);",
        "#[display(transparent,)] struct Wrapper<T> { value: T }",
        "enum Event<T> { #[display(\"unit\")] Unit, #[display(\"{0}\")] Tuple(T), #[display(\"{value:?}\")] Named { value: T }, #[display(\"empty\")] EmptyTuple(), #[display(\"empty\")] EmptyNamed {}, #[display(transparent)] Wrapped(T) }",
        "enum Empty {}",
        "#[display(\"{value}\")] struct Borrowed<'a, T: ?Sized, const N: usize> where T: 'a { value: &'a T, ignored: [u8; N] }",
        "#[display(\"{value}\")] struct Associated<T: Source> { value: T::Value }",
    ] {
        syn::parse2::<syn::ItemImpl>(expansion(source).unwrap()).unwrap();
    }
}

#[test]
fn error_uses_identical_templates_and_transparent_detection() {
    let input: DeriveInput =
        syn::parse_str("#[error(transparent)] struct Cause(#[source] Inner);").unwrap();
    assert!(is_transparent(&input.attrs, "error").unwrap());
    assert!(!is_transparent(&input.attrs, "display").unwrap());
    syn::parse2::<syn::ItemImpl>(expand_display(&input, "error").unwrap()).unwrap();
}

#[test]
fn format_traits_and_literal_fill_are_classified() {
    for (specification, expected) in [
        ("", FormatTrait::Display),
        ("+08.3", FormatTrait::Display),
        ("*>10", FormatTrait::Display),
        ("$^8", FormatTrait::Display),
        ("{<10", FormatTrait::Display),
        ("}>10", FormatTrait::Display),
        ("🦀<10.2", FormatTrait::Display),
        ("?", FormatTrait::Debug),
        ("#x?", FormatTrait::Debug),
        ("#X?", FormatTrait::Debug),
        ("#08b", FormatTrait::Binary),
        ("o", FormatTrait::Octal),
        ("x", FormatTrait::LowerHex),
        ("X ", FormatTrait::UpperHex),
        ("p", FormatTrait::Pointer),
        (".3e", FormatTrait::LowerExp),
        (".2E", FormatTrait::UpperExp),
    ] {
        assert_eq!(
            formatting_trait(specification, Span::call_site()).unwrap(),
            expected
        );
    }
}

#[test]
fn repeated_fields_reuse_arguments_but_keep_distinct_traits() {
    let input: DeriveInput = syn::parse_str("struct Value { name: String }").unwrap();
    let Data::Struct(data) = &input.data else {
        unreachable!()
    };
    let template = parse_template(
        &LitStr::new("{{{name:*>8}}} {name:?} {name}", Span::call_site()),
        &data.fields,
        &mut Names::new(&input),
    )
    .unwrap();
    assert_eq!(template.arguments.len(), 1);
    assert_eq!(
        template.requirements,
        vec![(0, FormatTrait::Display), (0, FormatTrait::Debug)]
    );
    assert_eq!(
        template.literal.value(),
        "{{{__ergonomics_argument0:*>8}}} {__ergonomics_argument0:?} {__ergonomics_argument0}"
    );
}

#[test]
fn pointer_and_value_captures_use_distinct_arguments_for_the_same_field() {
    let input: DeriveInput = syn::parse_str("struct Value { value: &'static u8 }").unwrap();
    let Data::Struct(data) = &input.data else {
        unreachable!()
    };
    let template = parse_template(
        &LitStr::new("{value} {value:p} {value:?} {value:p}", Span::call_site()),
        &data.fields,
        &mut Names::new(&input),
    )
    .unwrap();
    assert_eq!(template.arguments.len(), 2);
    assert!(!template.arguments[0].pointer);
    assert!(template.arguments[1].pointer);
    assert_eq!(template.literal.value(), "{__ergonomics_argument0} {__ergonomics_argument1:p} {__ergonomics_argument0:?} {__ergonomics_argument1:p}");
}

#[test]
fn pointer_requires_sized_actual_field_without_restricting_other_formats() {
    let implementation: syn::ItemImpl =
        syn::parse2(expansion("#[display(\"{0:p}\")] struct Pointer<T: ?Sized>(T);").unwrap())
            .unwrap();
    let predicates = implementation.generics.where_clause.unwrap().predicates;
    let rendered = ::quote::quote!(#predicates).to_string();
    assert!(rendered.contains("T : :: core :: fmt :: Pointer + :: core :: marker :: Sized"));
    let implementation: syn::ItemImpl =
        syn::parse2(expansion("#[display(\"{0:?}\")] struct Slice<T: ?Sized>(T);").unwrap())
            .unwrap();
    let predicates = implementation.generics.where_clause.unwrap().predicates;
    assert!(!::quote::quote!(#predicates).to_string().contains("Sized"));
}

#[test]
fn escaped_braces_and_empty_templates_need_no_arguments() {
    let input: DeriveInput = syn::parse_str("struct Unit;").unwrap();
    let Data::Struct(data) = &input.data else {
        unreachable!()
    };
    for literal in ["", "{{}}", "plain 🦀 {{name}}"] {
        let template = parse_template(
            &LitStr::new(literal, Span::call_site()),
            &data.fields,
            &mut Names::new(&input),
        )
        .unwrap();
        assert!(template.arguments.is_empty());
        assert!(template.requirements.is_empty());
        assert_eq!(template.literal.value(), literal);
    }
}

#[test]
fn literal_brace_fills_are_not_capture_delimiters() {
    let input: DeriveInput = syn::parse_str("struct Value { name: String }").unwrap();
    let Data::Struct(data) = &input.data else {
        unreachable!()
    };
    for (source, expected) in [
        ("{name:{<8}", "{__ergonomics_argument0:{<8}"),
        ("{name:}>8}", "{__ergonomics_argument0:}>8}"),
        ("{{{name:}>8}}}", "{{{__ergonomics_argument0:}>8}}}"),
        ("{name:{^8?}", "{__ergonomics_argument0:{^8?}"),
    ] {
        let template = parse_template(
            &LitStr::new(source, Span::call_site()),
            &data.fields,
            &mut Names::new(&input),
        )
        .unwrap();
        assert_eq!(template.literal.value(), expected);
        assert_eq!(template.arguments.len(), 1);
    }
}
