use ergonomics::Builder;

type MaybeText = Option<String>;

#[derive(Builder)]
struct AliasDefault {
    #[builder(default = None)]
    note: MaybeText,
}

#[test]
fn aliases_work_with_explicit_defaults_and_exact_setters() {
    assert!(AliasDefault::builder().build().note.is_none());
    let value = AliasDefault::builder()
        .note(Some(String::from("exact")))
        .build();
    assert_eq!(value.note.as_deref(), Some("exact"));
}

#[derive(Builder)]
struct QualifiedOptions {
    count: std::option::Option<u32>,
    label: ::core::option::Option<String>,
}

#[test]
fn qualified_option_spellings_support_both_setters() {
    let value = QualifiedOptions::builder()
        .count(4)
        .maybe_label(None)
        .build();
    assert_eq!(value.count, Some(4));
    assert!(value.label.is_none());
}

mod parenthesized_options {
    #![allow(unused_parens)]

    use ergonomics::Builder;

    #[derive(Builder)]
    struct ParenthesizedOptions {
        value: (Option<u8>),
        #[builder(required)]
        required: (Option<u8>),
    }

    #[test]
    fn parenthesized_options_preserve_optional_and_required_setters() {
        let omitted = ParenthesizedOptions::builder().required(None).build();
        assert_eq!(omitted.value, None);
        assert_eq!(omitted.required, None);

        let supplied = ParenthesizedOptions::builder()
            .value(7)
            .required(Some(8))
            .build();
        assert_eq!(supplied.value, Some(7));
        assert_eq!(supplied.required, Some(8));

        let explicit = ParenthesizedOptions::builder()
            .maybe_value(None)
            .required(None)
            .build();
        assert_eq!(explicit.value, None);
    }
}

#[derive(Builder)]
struct Keywords {
    r#type: u8,
    r#match: Option<bool>,
}

#[test]
fn raw_field_identifiers_have_usable_setters() {
    let value = Keywords::builder().r#type(3).r#match(true).build();
    assert_eq!(value.r#type, 3);
    assert_eq!(value.r#match, Some(true));

    let value = Keywords::builder().r#type(2).maybe_match(None).build();
    assert_eq!(value.r#match, None);
}

#[derive(Builder)]
struct Empty {}

#[test]
fn an_empty_named_struct_has_a_complete_builder() {
    let Empty {} = Empty::builder().build();
}

mod constant_field_names {
    #![allow(non_snake_case)]

    use ergonomics::Builder;

    const SHARED_NAME: usize = 5;

    #[derive(Builder)]
    struct ConstNamed<const N: usize> {
        N: usize,
    }

    #[derive(Builder)]
    struct ModuleConstantNamed {
        SHARED_NAME: usize,
    }

    #[test]
    fn field_names_do_not_become_constant_patterns_in_generated_code() {
        let value = ConstNamed::<3>::builder().N(7).build();
        assert_eq!(value.N, 7);

        let value = ModuleConstantNamed::builder().SHARED_NAME(11).build();
        assert_eq!(value.SHARED_NAME, 11);
        assert_eq!(SHARED_NAME, 5);
    }
}

#[derive(Builder)]
struct ScopedSelfDefault {
    #[builder(default = {
        struct Local;
        impl Local {
            fn make() -> Self {
                Self
            }
        }
        let _ = Local::make();
        9
    })]
    local: usize,
    #[builder(default = Self::default_value())]
    outer: usize,
}

impl ScopedSelfDefault {
    fn default_value() -> usize {
        13
    }
}

#[test]
fn self_in_a_default_expression_respects_nested_item_scopes() {
    let value = ScopedSelfDefault::builder().build();
    assert_eq!(value.local, 9);
    assert_eq!(value.outer, 13);
}

#[derive(Builder)]
struct Node<T> {
    value: T,
    #[builder(default = Self::empty())]
    next: Option<Box<Self>>,
}

impl<T> Node<T> {
    fn empty() -> Option<Box<Self>> {
        None
    }
}

#[test]
fn recursive_self_types_and_outer_self_defaults_compile_and_preserve_values() {
    let tail = Node::builder().value(7_u8).build();
    assert_eq!(tail.value, 7);
    assert!(tail.next.is_none());

    let head = Node::builder().value(8_u8).next(Box::new(tail)).build();
    assert_eq!(head.value, 8);
    let tail = head.next.expect("the supplied node remains owned");
    assert_eq!(tail.value, 7);
    assert!(tail.next.is_none());
}
