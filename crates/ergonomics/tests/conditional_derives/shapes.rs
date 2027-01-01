#[derive(ergonomics::Access)]
pub struct Tuple<T>(
    #[cfg(any())] pub u8,
    #[cfg(test)]
    #[get(name = value)]
    #[into(name = into_value)]
    pub T,
    #[get(copy, name = tag)] pub u8,
);

#[test]
fn tuple_getters_and_moves_use_the_compiler_selected_positions() {
    let value = Tuple(String::from("owned"), 9);
    assert_eq!(value.value(), "owned");
    assert_eq!(value.tag(), 9);
    assert_eq!(value.into_value(), "owned");
}

#[derive(ergonomics::Variants, ergonomics::Debug)]
pub enum Event<T> {
    #[cfg(any())]
    Removed,
    #[cfg(test)]
    #[variant(is, as_ref, try_into)]
    Value(#[cfg(any())] u8, #[cfg(test)] T),
    #[variant(is)]
    Ready,
}

#[test]
fn variant_payload_views_use_the_selected_arity() {
    let event = Event::Value(String::from("payload"));
    assert!(event.is_value());
    assert_eq!(event.as_value().map(String::as_str), Some("payload"));
    assert_eq!(format!("{event:?}"), "Value(\"payload\")");
    assert_eq!(event.try_into_value().ok().as_deref(), Some("payload"));
    assert!(Event::<String>::Ready.is_ready());
}

#[derive(ergonomics::Default, ergonomics::EnumCode)]
#[code(catalog)]
pub enum Mode {
    #[cfg(any())]
    #[code("ready")]
    Removed,
    #[cfg(test)]
    #[cfg_attr(all(), default, code("ready"))]
    Ready,
    #[code("busy")]
    Busy,
}

#[test]
fn catalogs_are_dense_after_variant_filtering() {
    assert_eq!(Mode::COUNT, 2);
    assert_eq!(Mode::CODES, &["ready", "busy"]);
    assert_eq!(Mode::default().as_str(), "ready");
    assert_eq!(Mode::Busy.index(), 1);
    assert_eq!(
        Mode::from_index(1).map(|value| value.as_str()),
        Some("busy")
    );
    assert!(Mode::from_index(2).is_none());
}

#[derive(ergonomics::Value, ergonomics::Display)]
#[value(from, as_ref, into_inner)]
#[display(transparent)]
pub struct Count(#[cfg(any())] u8, #[cfg(test)] u32);

#[test]
fn one_field_contracts_use_the_selected_shape() {
    let value = Count::from(42_u32);
    assert_eq!(*value.as_ref(), 42);
    assert_eq!(value.to_string(), "42");
    assert_eq!(value.into_inner(), 42);
}
