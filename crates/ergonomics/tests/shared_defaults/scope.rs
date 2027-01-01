use std::any::Any;

fn shortcut() -> bool {
    true
}

fn failure() -> Result<u8, &'static str> {
    Err("retained")
}

#[derive(ergonomics::Default, ergonomics::Builder)]
#[default(builder)]
struct Flow {
    #[builder(default = { if shortcut() { return 7; } 9 })]
    returned: u8,
    #[builder(default = { let value = failure()?; Ok(value) })]
    outcome: Result<u8, &'static str>,
    #[builder(default = 11)]
    later: u8,
}

#[test]
fn shared_return_and_question_mark_stay_inside_the_field_closure() {
    for value in [Flow::default(), Flow::builder().build()] {
        assert_eq!(value.returned, 7);
        assert_eq!(value.outcome, Err("retained"));
        assert_eq!(value.later, 11);
    }
}

#[derive(ergonomics::Default, ergonomics::Builder)]
#[default(builder)]
struct Coercions {
    #[builder(default = if shortcut() { Box::new(3_u8) } else { Box::new(5_u16) })]
    erased: Box<dyn Any>,
    #[builder(default = || 17)]
    callback: fn() -> u8,
    #[builder(default = &[1, 2, 3])]
    bytes: &'static [u8],
}

#[test]
fn shared_closures_receive_the_complete_expected_field_type() {
    for value in [Coercions::default(), Coercions::builder().build()] {
        assert_eq!(value.erased.downcast_ref::<u8>(), Some(&3));
        assert_eq!((value.callback)(), 17);
        assert_eq!(value.bytes, &[1, 2, 3]);
    }
}

fn factory() -> u8 {
    19
}

#[derive(ergonomics::Default, ergonomics::Builder)]
#[default(builder)]
struct LocalScopes {
    #[builder(default = self::factory())]
    module: u8,
    #[builder(default = {
        struct Local(u8);
        impl Local {
            fn new() -> Self { Self(23) }
            fn get(&self) -> u8 { self.0 }
        }
        Local::new().get()
    })]
    nested: u8,
}

#[test]
fn module_paths_and_nested_item_receivers_keep_their_own_scope() {
    for value in [LocalScopes::default(), LocalScopes::builder().build()] {
        assert_eq!(value.module, 19);
        assert_eq!(value.nested, 23);
    }
}

type Number = u8;

fn vector() -> Vec<Number> {
    vec![29, 31]
}

#[derive(ergonomics::Default, ergonomics::Builder)]
#[default(builder)]
struct FactoryBoundary {
    #[builder(default = vector())]
    value: Vec<Number>,
}

#[test]
fn ordinary_aliases_and_factories_can_supply_shared_defaults() {
    assert_eq!(FactoryBoundary::default().value, [29, 31]);
    assert_eq!(FactoryBoundary::builder().build().value, [29, 31]);
}

fn __ergonomics_default_value() -> u8 {
    37
}

#[derive(ergonomics::Default, ergonomics::Builder)]
#[default(builder)]
struct FreshNames<__ErgonomicsDefaultValue> {
    #[builder(default = __ergonomics_default_value())]
    r#type: u8,
    #[builder(default)]
    marker: core::marker::PhantomData<__ErgonomicsDefaultValue>,
}

#[test]
fn visible_input_names_do_not_capture_the_evaluation_helper() {
    assert_eq!(FreshNames::<()>::default().r#type, 37);
    assert_eq!(FreshNames::<()>::builder().build().r#type, 37);
}

macro_rules! legacy_value {
    () => {
        __ergonomics_default_value()
    };
}

#[derive(ergonomics::Default, ergonomics::Builder)]
#[default(builder)]
struct HiddenLegacyLookup {
    #[default(legacy_value!())]
    first: u8,
    #[builder(default = 41)]
    second: u8,
}

#[test]
fn a_shared_helper_never_enters_an_unshared_macro_lookup_scope() {
    let direct = HiddenLegacyLookup::default();
    assert_eq!((direct.first, direct.second), (37, 41));
    let built = HiddenLegacyLookup::builder().first(43).build();
    assert_eq!((built.first, built.second), (43, 41));
}
