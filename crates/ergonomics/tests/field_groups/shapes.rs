#[derive(ergonomics::FieldGroup)]
#[group(name = values, item = &u8, count = COUNT)]
struct Tuple(
    #[cfg(any())] MissingType,
    #[group(values)] u8,
    String,
    #[group(values)] u8,
);

#[test]
fn tuple_members_use_positions_after_conditional_selection() {
    let value = Tuple(4, String::from("not selected"), 9);
    assert_eq!(Tuple::COUNT, 2);
    assert_eq!(value.values(), [&4, &9]);
    assert_eq!(value.1, "not selected");
    assert!(core::ptr::eq(value.values()[1], &value.2));
}

#[derive(ergonomics::FieldGroup)]
#[group(name = values, item = &u8, count = COUNT)]
struct Empty {
    #[cfg(any())]
    #[group(values)]
    field: MissingType,
}

#[test]
fn an_all_disabled_group_keeps_its_empty_api() {
    assert_eq!(Empty::COUNT, 0);
    let empty = Empty {};
    let values: [&u8; 0] = empty.values();
    assert!(values.is_empty());
}

mod visibility {
    #[derive(ergonomics::FieldGroup)]
    #[group(name = values, item = &u8, count = COUNT, vis = pub(crate))]
    pub struct Restricted {
        #[group(values)]
        value: u8,
    }

    impl Restricted {
        pub fn new(value: u8) -> Self {
            Self { value }
        }
    }
}

#[test]
fn explicit_visibility_applies_to_both_generated_items() {
    assert_eq!(visibility::Restricted::COUNT, 1);
    assert_eq!(visibility::Restricted::new(5).values(), [&5]);
}

#[derive(ergonomics::FieldGroup)]
#[group(name = r#type, item = &[u8; N], count = COUNT)]
struct Generic<const N: usize> {
    #[group(r#type)]
    r#match: [u8; N],
}

#[test]
fn const_parameters_and_raw_names_keep_their_authored_meaning() {
    let value = Generic { r#match: [1, 2, 3] };
    assert_eq!(Generic::<3>::COUNT, 1);
    assert_eq!(value.r#type(), [&[1, 2, 3]]);
}
