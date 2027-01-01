use core::fmt;

pub struct Opaque;

pub struct Source<T> {
    pub name: String,
    pub values: Vec<T>,
}

pub struct View<'a, T> {
    pub name: &'a str,
    pub count: usize,
    pub hidden: &'a [T],
}

pub fn inspect<T>(source: &Source<T>) -> View<'_, T> {
    View {
        name: &source.name,
        count: source.values.len(),
        hidden: &source.values,
    }
}

#[derive(ergonomics::Debug)]
#[debug(explicit, non_exhaustive)]
pub struct Snapshot<T> {
    #[debug(summary = inspect::<T>, flatten(name, count))]
    pub source: Source<T>,
}

#[test]
fn selected_members_need_debug_but_source_and_summary_do_not() {
    let value = Snapshot {
        source: Source {
            name: "workers".into(),
            values: vec![Opaque, Opaque],
        },
    };
    assert_eq!(
        format!("{value:?}"),
        "Snapshot { name: \"workers\", count: 2, .. }"
    );
    let view = inspect(&value.source);
    assert_eq!(
        (view.name, view.count, view.hidden.len()),
        ("workers", 2, 2)
    );
}

#[test]
fn flattened_borrows_preserve_source_values_and_do_not_move_members() {
    let value = Snapshot {
        source: Source {
            name: "retained".into(),
            values: vec![Opaque],
        },
    };
    let original = value.source.name.as_ptr();
    assert_eq!(
        format!("{value:?}"),
        "Snapshot { name: \"retained\", count: 1, .. }"
    );
    assert_eq!(value.source.name.as_ptr(), original);
    assert_eq!(value.source.name, "retained");
}

#[derive(ergonomics::Debug)]
pub struct Reordered<T> {
    pub before: u8,
    #[debug(flatten(count, name), summary = inspect::<T>)]
    pub source: Source<T>,
    pub after: bool,
}

#[test]
fn selection_order_and_source_field_position_determine_output_order() {
    let value = Reordered {
        before: 3,
        source: Source {
            name: "selected".into(),
            values: vec![Opaque],
        },
        after: true,
    };
    assert_eq!(
        format!("{value:?}"),
        "Reordered { before: 3, count: 1, name: \"selected\", after: true }"
    );
    assert_eq!((value.before, value.after), (3, true));
}

#[derive(ergonomics::Debug)]
pub enum Event<T> {
    Data {
        #[debug(summary = inspect::<T>, flatten(name, count))]
        source: Source<T>,
    },
    Other {
        name: &'static str,
    },
    Idle,
}

#[test]
fn enum_flattening_keeps_variant_identity_and_variant_local_names() {
    let event = Event::Data {
        source: Source {
            name: "batch".into(),
            values: vec![Opaque],
        },
    };
    assert_eq!(format!("{event:?}"), "Data { name: \"batch\", count: 1 }");
    assert_eq!(
        format!("{:?}", Event::<Opaque>::Other { name: "other" }),
        "Other { name: \"other\" }"
    );
    assert_eq!(format!("{:?}", Event::<Opaque>::Idle), "Idle");
    if let Event::Data { source } = event {
        assert_eq!(source.values.len(), 1);
    }
    let other = Event::<Opaque>::Other { name: "other" };
    assert!(matches!(other, Event::Other { name: "other" }));
}

pub struct RawView {
    pub r#type: u8,
    pub r#match: bool,
}

pub fn raw_view(value: &RawView) -> &RawView {
    value
}

#[derive(ergonomics::Debug)]
pub struct Raw {
    #[debug(summary = raw_view, flatten(r#type, r#match))]
    pub view: RawView,
}

#[test]
fn raw_member_names_use_readable_labels() {
    let value = Raw {
        view: RawView {
            r#type: 4,
            r#match: true,
        },
    };
    assert_eq!(format!("{value:?}"), "Raw { type: 4, match: true }");
    assert_eq!(raw_view(&value.view).r#type, 4);
    assert!(raw_view(&value.view).r#match);
}

pub struct SliceView<T: ?Sized> {
    pub data: T,
}

pub fn borrow_view<T: ?Sized>(value: &SliceView<T>) -> &SliceView<T> {
    value
}

#[derive(ergonomics::Debug)]
pub struct UnsizedMember<T: fmt::Debug + ?Sized> {
    #[debug(summary = borrow_view::<T>, flatten(data))]
    pub view: SliceView<T>,
}

#[test]
fn selected_unsized_member_is_formatted_through_a_shared_reference() {
    let value = UnsizedMember {
        view: SliceView { data: [1, 2, 3] },
    };
    let tail: &UnsizedMember<[u8]> = &value;
    assert_eq!(format!("{tail:?}"), "UnsizedMember { data: [1, 2, 3] }");
    assert_eq!(borrow_view(&tail.view).data.len(), 3);
}

struct Expected<'a>(&'a Reordered<Opaque>);

impl fmt::Debug for Expected<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let value = self.0;
        formatter
            .debug_struct("Reordered")
            .field("before", &value.before)
            .field("count", &value.source.values.len())
            .field("name", &value.source.name)
            .field("after", &value.after)
            .finish()
    }
}

#[test]
fn flattened_output_retains_native_pretty_and_numeric_format_flags() {
    let value = Reordered {
        before: 31,
        source: Source {
            name: "rows".into(),
            values: vec![Opaque],
        },
        after: false,
    };
    let expected = Expected(&value);
    assert_eq!(format!("{value:?}"), format!("{expected:?}"));
    assert_eq!(format!("{value:#?}"), format!("{expected:#?}"));
    assert_eq!(format!("{value:x?}"), format!("{expected:x?}"));
    assert_eq!(format!("{value:#X?}"), format!("{expected:#X?}"));
}
