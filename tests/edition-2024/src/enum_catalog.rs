//! Catalog generation needs no implicit imports, allocation, or facade spelling.

#![no_implicit_prelude]
#![deny(warnings)]
#![forbid(unsafe_code)]

extern crate core;
extern crate ergonomics;

#[derive(ergonomics::EnumCode)]
#[code(catalog, display, from_str)]
#[repr(i16)]
pub enum Mode<const N: core::primitive::usize = 4>
where
    [(); N]: core::marker::Sized,
{
    #[code("ready", alias = "r")]
    Some = -9,
    #[code("closed")]
    None = 70,
    #[code("failed")]
    Err = 1000,
}

pub const READY_INDEX: core::primitive::usize = Mode::<7>::Some.index();
pub const SELECTED: core::option::Option<Mode<7>> = Mode::<7>::from_index(1);
pub const VALUES: [Mode<7>; 3] = Mode::<7>::ALL;
pub const COUNTS: [u8; Mode::<7>::COUNT] = [0; Mode::<7>::COUNT];

pub fn exercise() -> core::result::Result<core::primitive::bool, ModeParseError> {
    let parsed = <Mode<7> as core::str::FromStr>::from_str("r")?;
    let values: [Mode<7>; 3] = Mode::<7>::ALL;
    let index: fn(&Mode<7>) -> core::primitive::usize = Mode::<7>::index;
    let lookup: fn(core::primitive::usize) -> core::option::Option<Mode<7>> = Mode::<7>::from_index;
    core::result::Result::Ok(
        parsed.index() == READY_INDEX
            && Mode::<7>::COUNT == 3
            && values[0].as_str() == "ready"
            && values[1].index() == 1
            && values[2].index() == 2
            && index(&VALUES[2]) == 2
            && SELECTED.unwrap().as_str() == "closed"
            && COUNTS == [0, 0, 0]
            && lookup(2).unwrap().as_str() == "failed"
            && core::matches!(
                lookup(core::primitive::usize::MAX),
                core::option::Option::None
            ),
    )
}

#[derive(ergonomics::EnumCode)]
#[code(catalog)]
pub enum Owned {
    #[code("first")]
    First,
    #[code("second")]
    Second,
}

impl core::ops::Drop for Owned {
    fn drop(&mut self) {}
}

pub const OWNED: [Owned; 2] = Owned::ALL;

pub fn owned_catalog() -> [Owned; 2] {
    Owned::ALL
}
