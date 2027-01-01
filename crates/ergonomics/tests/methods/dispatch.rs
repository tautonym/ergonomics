struct Cursor {
    value: u32,
}

impl Cursor {
    fn existing(&self) -> u32 {
        self.value * 2
    }
}

fn step(value: u32) -> u32 {
    value + 1
}

#[ergonomics::method]
fn recursive(cursor: &Cursor, remaining: u32) -> u32 {
    if remaining == 0 {
        cursor.value
    } else {
        step(recursive(cursor, remaining - 1))
    }
}

#[ergonomics::method]
fn shadow(cursor: &Cursor, shadow: u32) -> u32 {
    cursor.value + shadow
}

#[ergonomics::method]
#[allow(non_upper_case_globals)]
fn shadow_const<const shadow_const: usize>(cursor: &Cursor) -> usize {
    cursor.value as usize + shadow_const
}

#[ergonomics::method]
fn r#type(cursor: &Cursor) -> u32 {
    cursor.value
}

#[ergonomics::method(name = r#match)]
fn matches(cursor: &Cursor, expected: u32) -> bool {
    cursor.value == expected
}

mod model {
    pub(super) struct Value {
        pub(super) value: usize,
    }
}

#[ergonomics::method(name = doubled)]
fn double_value(value: &self::model::Value) -> usize {
    value.value * 2
}

#[test]
fn recursion_helpers_and_existing_methods_keep_their_original_resolution() {
    let cursor = Cursor { value: 10 };
    assert_eq!(cursor.recursive(4), recursive(&cursor, 4));
    assert_eq!(cursor.recursive(4), 14);
    assert_eq!(cursor.existing(), 20);
}

#[test]
fn value_parameters_and_const_generics_cannot_shadow_generated_dispatch() {
    let cursor = Cursor { value: 7 };
    assert_eq!(cursor.shadow(5), shadow(&cursor, 5));
    assert_eq!(cursor.shadow_const::<11>(), shadow_const::<11>(&cursor));
    assert_eq!(cursor.shadow_const::<11>(), 18);
}

#[test]
fn raw_method_names_and_explicit_renames_retain_the_original_free_functions() {
    let cursor = Cursor { value: 29 };
    let raw: fn(&Cursor) -> u32 = Cursor::r#type;
    let renamed: fn(&Cursor, u32) -> bool = Cursor::r#match;
    assert_eq!(raw(&cursor), r#type(&cursor));
    assert_eq!(renamed(&cursor, 29), matches(&cursor, 29));
    assert!(cursor.r#match(cursor.r#type()));
}

#[test]
fn qualified_owner_paths_generate_methods_on_the_named_type() {
    let value = model::Value { value: 17 };
    assert_eq!(value.doubled(), double_value(&value));
    assert_eq!(value.doubled(), 34);
}
