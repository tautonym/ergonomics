//! Shared defaults remain core-only and independent of derive order.

#![no_implicit_prelude]
#![deny(warnings)]
#![forbid(unsafe_code)]

extern crate core;
extern crate ergonomics;

pub struct Default;
pub struct FnOnce;
pub struct Some;
pub struct None;

#[derive(ergonomics::Default, ergonomics::Builder)]
#[default(builder)]
pub struct Options<'a, T: ?core::marker::Sized, const N: usize> {
    #[builder(default = 13)]
    pub count: u8,
    #[builder(default = Self::seed())]
    pub r#gen: u8,
    #[builder(default = [7; N])]
    pub bytes: [u8; N],
    #[builder(default)]
    pub borrowed: core::option::Option<&'a T>,
    #[builder(default = core::option::Option::Some(31))]
    pub optional: core::option::Option<u8>,
}

impl<T: ?core::marker::Sized, const N: usize> Options<'_, T, N> {
    fn seed() -> u8 {
        23
    }
}

#[derive(ergonomics::Builder, ergonomics::Default)]
#[default(builder)]
pub struct Reverse {
    #[builder(default = 37)]
    pub value: u8,
}

#[derive(ergonomics::Default)]
#[default(builder)]
pub struct Standalone {
    #[builder(default = 41)]
    pub value: u8,
}

pub fn exercise() {
    let direct = <Options<'_, str, 3> as core::default::Default>::default();
    core::assert_eq!(direct.count, 13);
    core::assert_eq!(direct.r#gen, 23);
    core::assert_eq!(direct.bytes, [7, 7, 7]);
    core::assert!(direct.borrowed.is_none());
    core::assert_eq!(direct.optional, core::option::Option::Some(31));

    let supplied = Options::<'_, str, 3>::builder()
        .count(29)
        .borrowed("scope")
        .maybe_optional(core::option::Option::None)
        .build();
    core::assert_eq!(supplied.count, 29);
    core::assert_eq!(supplied.r#gen, 23);
    core::assert_eq!(supplied.borrowed, core::option::Option::Some("scope"));
    core::assert!(supplied.optional.is_none());
    core::assert_eq!(<Reverse as core::default::Default>::default().value, 37);
    core::assert_eq!(Reverse::builder().build().value, 37);
    core::assert_eq!(<Standalone as core::default::Default>::default().value, 41);
}
