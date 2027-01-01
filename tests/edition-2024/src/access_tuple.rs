//! Tuple operations keep explicit names and core-only hygiene.

#![no_implicit_prelude]
#![deny(warnings)]
#![forbid(unsafe_code)]

extern crate core;
extern crate ergonomics;

pub struct Opaque(pub u8);
pub struct Some;
pub struct None;

#[derive(ergonomics::Access)]
pub struct Tuple<'a, T: ?core::marker::Sized, const N: usize>(
    pub u8,
    #[get(name = value)] pub &'a T,
    #[get(option_deref, name = optional, vis = pub(crate))] pub core::option::Option<&'a T>,
    #[get(copy, const_fn, name = r#gen)] pub u8,
    #[get(const_fn, name = bytes)] pub [u8; N],
    #[into(name = into_inner)] pub core::option::Option<&'a T>,
);

#[derive(ergonomics::Access)]
pub struct Count(#[get(copy, const_fn, receiver = self, name = value)] pub u16);

impl core::clone::Clone for Count {
    fn clone(&self) -> Self {
        *self
    }
}

impl core::marker::Copy for Count {}

pub const COUNT: u16 = Count(7).value();

pub fn projected<'owner, T: ?core::marker::Sized>(
    owner: &'owner Tuple<'_, T, 3>,
) -> core::option::Option<&'owner T> {
    owner.optional()
}

pub fn exercise() {
    let opaque = Opaque(5);
    let owner = Tuple(
        0,
        &opaque,
        core::option::Option::Some(&opaque),
        9,
        [1, 2, 3],
        core::option::Option::Some(&opaque),
    );
    core::assert_eq!(owner.value().0, 5);
    core::assert!(core::ptr::eq(*owner.value(), &opaque));
    core::assert!(core::ptr::eq(projected(&owner).unwrap(), &opaque));
    core::assert_eq!(owner.r#gen(), 9);
    core::assert_eq!(owner.bytes(), &[1, 2, 3]);
    core::assert_eq!(owner.into_inner().unwrap().0, 5);
    core::assert_eq!(COUNT, 7);
    core::assert_eq!(Count(11).value(), 11);
}
