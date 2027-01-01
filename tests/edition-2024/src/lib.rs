#![deny(warnings)]
#![no_std]
pub mod access_optional;
pub mod access_tuple;
pub mod checked_with;
pub mod const_access;
pub mod constructor_aliases;
pub mod constructor_builder_inputs;
pub mod debug;
pub mod debug_adoption;
pub mod debug_formatting;
pub mod debug_policies;
pub mod debug_presentation;
pub mod debug_variant_literals;
pub mod delegation;
pub mod enum_catalog;
pub mod enum_codes;
pub mod ergonomic_batch;
pub mod error_conversions;
pub mod extensions;
pub mod extensions_async;
pub mod forwarding;
pub mod function_builder_inputs;
pub mod generic_constructors;
pub mod method_builder_inputs;
pub mod method_builders;
pub mod methods;
pub mod methods_async;
pub mod methods_generic;
pub mod opaque_outputs;
pub mod owner_checked_with;
pub mod patch_lookup;
pub mod patches;
pub mod pinned_delegation;
pub mod record_validation;
pub mod shared_defaults;
pub mod trait_delegation;
pub mod validated;

mod variants_base;
pub use variants_base::*;

#[derive(ergonomics::Display)]
pub enum FormattedEvent<'a, T: ?Sized> {
    #[display("{value}")]
    Borrowed { value: &'a T },
    #[display("{0:02x}")]
    Byte(u8),
    #[display("ready")]
    Ready,
}

#[derive(Debug, ergonomics::Error)]
#[error("bad value {value}")]
pub struct ValueError {
    pub value: u16,
}

#[derive(Debug, ergonomics::Error)]
#[error("request {label}: {cause}")]
pub struct RequestError<'a> {
    pub label: &'a str,
    #[source(deref)]
    pub cause: &'a ValueError,
}

#[derive(Debug, ergonomics::Error)]
pub enum OperationError {
    #[error("failed: {cause}")]
    Failed {
        #[source]
        cause: ValueError,
    },
    #[error(transparent)]
    Value(#[from] ValueError),
    #[error("closed")]
    Closed,
}

pub fn write_event(
    writer: &mut impl core::fmt::Write,
    event: &FormattedEvent<'_, str>,
) -> core::fmt::Result {
    write!(writer, "{event}")
}

pub fn request_source<'e>(
    error: &'e RequestError<'_>,
) -> Option<&'e (dyn core::error::Error + 'static)> {
    core::error::Error::source(error)
}

pub fn convert_value(value: u16) -> OperationError {
    ValueError { value }.into()
}

#[derive(ergonomics::Value)]
#[value(from, as_ref, into_inner)]
pub struct BorrowedArray<'a, T, const N: usize>
where
    T: 'a,
{
    r#type: &'a [T; N],
}

#[derive(ergonomics::Value)]
#[value(try_from = Self::new, error = (), as_ref(deref), into_inner)]
pub struct NonemptyName<'a>(&'a str);

impl<'a> NonemptyName<'a> {
    pub fn new(value: &'a str) -> Result<Self, ()> {
        if value.is_empty() {
            Err(())
        } else {
            Ok(Self(value))
        }
    }
}

#[derive(ergonomics::Value)]
#[value(from_str = Self::parse, error = ValueError, as_ref, into_inner)]
pub struct ParsedValue(u16);

impl ParsedValue {
    pub fn parse(value: &str) -> Result<Self, ValueError> {
        value.parse().map(Self).map_err(|_| ValueError { value: 0 })
    }
}

pub fn array_view<'b, 'a, T, const N: usize>(value: &'b BorrowedArray<'a, T, N>) -> &'b &'a [T; N] {
    value.as_ref()
}

pub fn checked_name(value: &str) -> Result<NonemptyName<'_>, ()> {
    value.try_into()
}

pub struct CheckedEvent<'a, T, const N: usize> {
    original: &'a [T; N],
    first: T,
    name: NonemptyName<'a>,
}

#[ergonomics::builder]
impl<'a, T, const N: usize> CheckedEvent<'a, T, N>
where
    T: 'a,
{
    #[builder]
    pub fn checked(
        values: &'a [T; N],
        label: &'a str,
        #[builder(default = N)] maximum: usize,
    ) -> Result<Self, ()>
    where
        T: Clone,
    {
        if N > maximum {
            return Err(());
        }
        let first = values.first().ok_or(())?.clone();
        Ok(Self {
            original: values,
            first,
            name: label.try_into()?,
        })
    }
}

pub fn checked_event<'a, T: Clone, const N: usize>(
    values: &'a [T; N],
    label: &'a str,
) -> Result<CheckedEvent<'a, T, N>, ()> {
    CheckedEvent::builder().values(values).label(label).build()
}

pub fn checked_event_view<'e, 'a, T, const N: usize>(
    event: &'e CheckedEvent<'a, T, N>,
) -> (&'a [T; N], &'e T, &'a str) {
    (event.original, &event.first, event.name.0)
}

#[derive(ergonomics::Clone, ergonomics::Copy)]
pub enum Snapshot<'a, T: ?Sized, const N: usize> {
    Borrowed { r#type: &'a T, bytes: &'a [u8; N] },
    Sequence(u64),
    Empty,
    EmptyTuple(),
    EmptyNamed {},
}

pub fn clone_snapshot<'a, T: ?Sized, const N: usize>(
    snapshot: &Snapshot<'a, T, N>,
) -> Snapshot<'a, T, N> {
    core::clone::Clone::clone(snapshot)
}

pub fn copy_snapshot<'a, T: ?Sized, const N: usize>(
    snapshot: Snapshot<'a, T, N>,
) -> (Snapshot<'a, T, N>, Snapshot<'a, T, N>) {
    (snapshot, snapshot)
}

#[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::Hash)]
pub enum CacheKey<'a, Tag, const N: usize> {
    Named {
        r#type: &'a str,
        bytes: &'a [u8; N],
        tag: core::marker::PhantomData<Tag>,
    },
    Sequence(u64),
    Ready,
    EmptyTuple(),
    EmptyNamed {},
}

pub fn equal_cache_keys<Tag, const N: usize>(
    left: &CacheKey<'_, Tag, N>,
    right: &CacheKey<'_, Tag, N>,
) -> bool {
    left == right
}

pub fn hash_cache_key<Tag, const N: usize, H: core::hash::Hasher>(
    key: &CacheKey<'_, Tag, N>,
    state: &mut H,
) {
    core::hash::Hash::hash(key, state);
}

#[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::PartialOrd, ergonomics::Ord)]
#[repr(i16)]
pub enum OrderedEvent<'a, Tag, const N: usize> {
    Named {
        r#type: &'a str,
        bytes: &'a [u8; N],
        marker: core::marker::PhantomData<Tag>,
    } = 200,
    Sequence(u64) = -10,
    Ready,
    EmptyTuple(),
    EmptyNamed {},
}

pub fn compare_ordered_events<Tag, const N: usize>(
    left: &OrderedEvent<'_, Tag, N>,
    right: &OrderedEvent<'_, Tag, N>,
) -> core::cmp::Ordering {
    core::cmp::Ord::cmp(left, right)
}

pub fn partially_compare_ordered_events<Tag, const N: usize>(
    left: &OrderedEvent<'_, Tag, N>,
    right: &OrderedEvent<'_, Tag, N>,
) -> Option<core::cmp::Ordering> {
    core::cmp::PartialOrd::partial_cmp(left, right)
}

#[derive(ergonomics::Default)]
#[default(bound())]
pub enum InitialEvent<'a, T: ?Sized> {
    Borrowed(&'a T),
    #[default]
    Waiting {
        #[default("waiting")]
        label: &'a str,
        value: Option<&'a T>,
    },
}

pub fn initial_event<'a, T: ?Sized>() -> InitialEvent<'a, T> {
    core::default::Default::default()
}

pub fn initial_event_label<'a>(event: &InitialEvent<'a, str>) -> Option<&'a str> {
    match event {
        InitialEvent::Waiting { label, .. } => Some(*label),
        InitialEvent::Borrowed(_) => None,
    }
}

#[deny(warnings)]
pub mod private_bound_policies;
