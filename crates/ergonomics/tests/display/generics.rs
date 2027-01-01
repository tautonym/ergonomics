use ergonomics::Display;
use std::fmt;
use std::marker::PhantomData;

struct NoFormattingTraits;

#[derive(Display)]
#[display("{count} records")]
struct Summary<T> {
    count: u16,
    hidden: T,
}

#[derive(Display)]
enum GenericEvent<T> {
    #[display("hidden")]
    Hidden(T),
    #[display("count {count}")]
    Count { count: u16, hidden: T },
}

#[test]
fn unreferenced_fields_do_not_add_formatting_bounds() {
    let summary = Summary {
        count: 9,
        hidden: NoFormattingTraits,
    };
    assert_eq!(summary.to_string(), "9 records");
    let _ = summary.hidden;
    assert_eq!(
        GenericEvent::Hidden(NoFormattingTraits).to_string(),
        "hidden"
    );
    let event = GenericEvent::Count {
        count: 7,
        hidden: NoFormattingTraits,
    };
    assert_eq!(event.to_string(), "count 7");
    let GenericEvent::Count { hidden, .. } = event else {
        panic!("expected count");
    };
    let _ = hidden;
}

#[derive(Display)]
#[display("{marker:?}")]
struct PhantomMessage<T> {
    marker: PhantomData<T>,
}

struct UnconditionallyDisplay<T>(PhantomData<T>);

impl<T> fmt::Display for UnconditionallyDisplay<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("independent")
    }
}

#[derive(Display)]
#[display("{value}")]
struct WrappedMessage<T> {
    value: UnconditionallyDisplay<T>,
}

#[test]
fn formatting_bounds_apply_to_actual_field_types_not_each_generic_parameter() {
    let phantom = PhantomMessage::<NoFormattingTraits> {
        marker: PhantomData,
    };
    assert_eq!(
        phantom.to_string(),
        format!("{:?}", PhantomData::<NoFormattingTraits>)
    );
    let wrapped = WrappedMessage::<NoFormattingTraits> {
        value: UnconditionallyDisplay(PhantomData),
    };
    assert_eq!(wrapped.to_string(), "independent");
}

trait Model {
    type View: ?Sized;
}

struct TextModel;

impl Model for TextModel {
    type View = str;
}

#[derive(Display)]
#[display("{value} / {bytes:?}")]
struct Snapshot<'a, M: Model, const N: usize>
where
    M::View: 'a,
{
    value: &'a M::View,
    bytes: &'a [u8; N],
}

#[test]
fn lifetimes_const_generics_associated_types_and_where_clauses_survive() {
    let owned = String::from("snapshot");
    let snapshot = Snapshot::<TextModel, 3> {
        value: owned.as_str(),
        bytes: &[1, 2, 3],
    };
    assert_eq!(snapshot.to_string(), "snapshot / [1, 2, 3]");
}

#[derive(Display)]
#[display("{value:?}")]
struct SliceMessage<T: ?Sized> {
    value: T,
}

#[test]
fn unsized_tail_fields_are_formatted_by_reference() {
    let sized = SliceMessage { value: [2, 4, 6] };
    let unsized_message: &SliceMessage<[u8]> = &sized;
    assert_eq!(unsized_message.to_string(), "[2, 4, 6]");
}

#[derive(Display)]
enum Chain {
    #[display("end")]
    End,
    #[display("next -> {0}")]
    Next(Box<Self>),
}

#[test]
fn recursive_self_fields_keep_their_original_impl_scope() {
    let chain = Chain::Next(Box::new(Chain::Next(Box::new(Chain::End))));
    assert_eq!(chain.to_string(), "next -> next -> end");
}
