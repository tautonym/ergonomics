use super::flatten::Opaque;

pub struct Input<'a, T: ?Sized, const N: usize> {
    pub context: &'a T,
    pub bytes: &'a [u8; N],
}

pub struct Metadata<'a> {
    pub first: Option<&'a u8>,
    pub count: usize,
}

pub fn inspect<'a, T: ?Sized, const N: usize>(input: &Input<'a, T, N>) -> Metadata<'a> {
    Metadata {
        first: input.bytes.first(),
        count: N,
    }
}

#[derive(ergonomics::Debug)]
#[debug(explicit)]
pub struct Packet<'a, T: ?Sized, const N: usize> {
    #[debug(summary = inspect::<T, N>, flatten(first, count))]
    pub source: Input<'a, T, N>,
}

#[test]
fn lifetimes_const_generics_and_unsized_context_need_no_debug_bound() {
    let context = [Opaque, Opaque];
    let bytes = [4, 7, 9];
    let value: Packet<'_, [Opaque], 3> = Packet {
        source: Input {
            context: &context,
            bytes: &bytes,
        },
    };
    assert_eq!(format!("{value:?}"), "Packet { first: Some(4), count: 3 }");
    assert!(core::ptr::eq(value.source.context, context.as_slice()));
    assert!(core::ptr::eq(
        inspect(&value.source).first.unwrap(),
        &bytes[0]
    ));
}

#[derive(ergonomics::Debug)]
pub struct Associated<T> {
    #[debug(summary = Self::summary, flatten(count))]
    pub entries: Vec<T>,
}

impl<T> Associated<T> {
    pub fn summary(entries: &[T]) -> Metadata<'static> {
        Metadata {
            first: None,
            count: entries.len(),
        }
    }
}

#[test]
fn self_callback_paths_resolve_to_the_owner() {
    let value = Associated {
        entries: vec![Opaque, Opaque],
    };
    assert_eq!(format!("{value:?}"), "Associated { count: 2 }");
    assert_eq!(Associated::<Opaque>::summary(&value.entries).count, 2);
}

pub trait Inspect<T: ?Sized> {
    fn inspect(input: &T) -> Metadata<'static>;
}
pub struct Inspector;

impl<T> Inspect<[T]> for Inspector {
    fn inspect(input: &[T]) -> Metadata<'static> {
        Metadata {
            first: None,
            count: input.len(),
        }
    }
}

#[derive(ergonomics::Debug)]
pub struct Qualified<T> {
    #[debug(summary = <Inspector as Inspect<[T]>>::inspect, flatten(count))]
    pub entries: Vec<T>,
}

#[test]
fn qualified_callback_paths_keep_authored_borrow_coercions() {
    let value = Qualified {
        entries: vec![Opaque],
    };
    assert_eq!(format!("{value:?}"), "Qualified { count: 1 }");
    assert_eq!(
        <Inspector as Inspect<[Opaque]>>::inspect(&value.entries).count,
        1
    );
}

#[derive(ergonomics::Debug)]
#[debug(bound())]
pub struct Node {
    #[debug(rename = "child")]
    pub next: Option<Box<Node>>,
}

#[test]
fn renaming_respects_explicit_bound_overrides_for_recursive_types() {
    let value = Node {
        next: Some(Box::new(Node { next: None })),
    };
    assert_eq!(
        format!("{value:?}"),
        "Node { child: Some(Node { child: None }) }"
    );
    assert!(value.next.unwrap().next.is_none());
}

pub struct Names {
    pub __ergonomics_debug_builder: usize,
    pub __ergonomics_debug_summary: usize,
}

pub fn names(value: &Names) -> &Names {
    value
}

#[derive(ergonomics::Debug)]
pub struct Hygienic {
    #[debug(summary = names, flatten(__ergonomics_debug_builder, __ergonomics_debug_summary))]
    pub __ergonomics_debug_field: Names,
    #[debug(rename = "formatter")]
    pub __ergonomics_debug_formatter: u8,
}

#[test]
fn generated_local_names_do_not_capture_source_or_summary_members() {
    let value = Hygienic {
        __ergonomics_debug_field: Names {
            __ergonomics_debug_builder: 2,
            __ergonomics_debug_summary: 5,
        },
        __ergonomics_debug_formatter: 8,
    };
    assert_eq!(
        format!("{value:?}"),
        "Hygienic { __ergonomics_debug_builder: 2, __ergonomics_debug_summary: 5, formatter: 8 }"
    );
    assert_eq!(
        names(&value.__ergonomics_debug_field).__ergonomics_debug_summary,
        5
    );
    assert_eq!(value.__ergonomics_debug_formatter, 8);
}
