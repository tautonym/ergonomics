#![no_std]
#![forbid(unsafe_code)]
#![doc = include_str!("crate.md")]

#[doc(inline)]
#[doc = include_str!("examples/named_calls.md")]
pub use ergonomics_macros::builder;

#[doc(inline)]
#[doc = include_str!("examples/delegate.md")]
pub use ergonomics_macros::delegate;

#[doc(inline)]
#[doc = include_str!("examples/extension.md")]
pub use ergonomics_macros::extension;

#[doc(inline)]
#[doc = include_str!("examples/forward.md")]
pub use ergonomics_macros::forward;

#[doc(inline)]
#[doc = include_str!("examples/method.md")]
pub use ergonomics_macros::method;

#[doc(inline)]
#[doc = include_str!("examples/access.md")]
pub use ergonomics_macros::Access;

#[doc(inline)]
#[doc = include_str!("examples/builder.md")]
pub use ergonomics_macros::Builder;

#[doc(inline)]
#[doc = include_str!("examples/clone.md")]
pub use ergonomics_macros::Clone;

#[doc(inline)]
#[doc = include_str!("examples/copy.md")]
pub use ergonomics_macros::Copy;

#[doc(inline)]
#[doc = include_str!("examples/debug.md")]
pub use ergonomics_macros::Debug;

#[doc(inline)]
#[doc = include_str!("examples/default.md")]
pub use ergonomics_macros::Default;

#[doc(inline)]
#[doc = include_str!("examples/display.md")]
pub use ergonomics_macros::Display;

#[doc(inline)]
#[doc = include_str!("examples/enum_code.md")]
pub use ergonomics_macros::EnumCode;

#[doc(inline)]
#[doc = include_str!("examples/eq.md")]
pub use ergonomics_macros::Eq;

#[doc(inline)]
#[doc = include_str!("examples/error.md")]
pub use ergonomics_macros::Error;

#[doc(inline)]
#[doc = include_str!("examples/field_group.md")]
pub use ergonomics_macros::FieldGroup;

#[doc(inline)]
#[doc = include_str!("examples/hash.md")]
pub use ergonomics_macros::Hash;

#[doc(inline)]
#[doc = include_str!("examples/ord.md")]
pub use ergonomics_macros::Ord;

#[doc(inline)]
#[doc = include_str!("examples/partial_eq.md")]
pub use ergonomics_macros::PartialEq;

#[doc(inline)]
#[doc = include_str!("examples/partial_ord.md")]
pub use ergonomics_macros::PartialOrd;

#[doc(inline)]
#[doc = include_str!("examples/patch.md")]
pub use ergonomics_macros::Patch;

#[doc(inline)]
#[doc = include_str!("examples/validate.md")]
pub use ergonomics_macros::Validate;

#[doc(inline)]
#[doc = include_str!("examples/validated.md")]
pub use ergonomics_macros::Validated;

#[doc(inline)]
#[doc = include_str!("examples/value.md")]
pub use ergonomics_macros::Value;

#[doc(inline)]
#[doc = include_str!("examples/variants.md")]
pub use ergonomics_macros::Variants;

#[doc(inline)]
#[doc = include_str!("examples/with.md")]
pub use ergonomics_macros::With;
