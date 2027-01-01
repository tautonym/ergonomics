use std::marker::PhantomData;

#[derive(ergonomics::Default)]
struct ExpressionForms {
    #[default((2_u8, 3_u8),)]
    pair: (u8, u8),
    #[default(vec![1, 2, 3])]
    values: Vec<u8>,
    #[default({
        let prefix = "audit";
        format!("{prefix}.events")
    })]
    topic: String,
}

#[test]
fn ordinary_expression_macros_blocks_and_tuple_values_are_supported() {
    let value = ExpressionForms::default();
    assert_eq!(value.pair, (2, 3));
    assert_eq!(value.values, [1, 2, 3]);
    assert_eq!(value.topic, "audit.events");
}

fn baseline() -> u16 {
    17
}

#[derive(ergonomics::Default)]
struct Independent {
    #[default(2)]
    baseline: u16,
    #[default(baseline())]
    other: u16,
}

#[test]
fn field_names_do_not_create_implicit_bindings_for_other_initializers() {
    let value = Independent::default();
    assert_eq!(value.baseline, 2);
    assert_eq!(value.other, 17);
}

mod shadowed {
    pub struct Default;
    pub struct Sized;
    pub struct Option;

    #[derive(ergonomics::Default)]
    pub struct Value {
        #[default(9)]
        pub r#type: u8,
        pub marker: core::marker::PhantomData<(Default, Sized, Option)>,
        pub optional: core::option::Option<u8>,
    }
}

#[test]
fn raw_fields_and_shadowed_names_preserve_the_standard_trait_identity() {
    let value: shadowed::Value = core::default::Default::default();
    assert_eq!(value.r#type, 9);
    assert!(value.optional.is_none());
    let _: PhantomData<_> = value.marker;
}
