//! Optional views stay hygienic without the implicit prelude or allocation.

#![no_implicit_prelude]
#![deny(warnings)]
#![forbid(unsafe_code)]

extern crate core;
extern crate ergonomics;

pub struct Opaque(pub u8);
pub struct Some;
pub struct None;

#[derive(ergonomics::Access)]
pub struct Optional<'a, T, const N: usize> {
    #[get(option_ref)]
    #[into(vis = pub(crate))]
    pub record: core::option::Option<T>,
    #[get(option_deref)]
    pub name: core::option::Option<&'a str>,
    #[get(option_deref, vis = pub(crate))]
    pub bytes: core::option::Option<&'a [u8]>,
    #[get(option_ref)]
    pub fixed: core::option::Option<[u8; N]>,
    #[get(option_deref)]
    pub candidate: core::option::Option<T>,
    #[get(copy, const_fn, vis = pub(crate))]
    pub r#gen: u8,
}

pub fn projected<'a, T: core::ops::Deref>(
    owner: &'a Optional<'_, T, 3>,
) -> core::option::Option<&'a T::Target> {
    owner.candidate()
}

pub fn exercise() {
    let owner = Optional {
        record: core::option::Option::Some(Opaque(7)),
        name: core::option::Option::Some("worker"),
        bytes: core::option::Option::Some(&[1, 2, 3]),
        fixed: core::option::Option::Some([4, 5, 6]),
        candidate: core::option::Option::None,
        r#gen: 2,
    };
    core::assert_eq!(owner.record().unwrap().0, 7);
    core::assert!(core::ptr::eq(
        owner.record().unwrap(),
        owner.record.as_ref().unwrap(),
    ));
    core::assert_eq!(owner.name(), core::option::Option::Some("worker"));
    core::assert_eq!(owner.bytes().unwrap(), &[1, 2, 3]);
    core::assert_eq!(owner.fixed(), core::option::Option::Some(&[4, 5, 6]));
    core::assert_eq!(owner.r#gen(), 2);
    core::assert_eq!(owner.into_record().unwrap().0, 7);

    let absent: Optional<'_, &str, 3> = Optional {
        record: core::option::Option::None,
        name: core::option::Option::None,
        bytes: core::option::Option::None,
        fixed: core::option::Option::None,
        candidate: core::option::Option::None,
        r#gen: 0,
    };
    core::assert!(absent.record().is_none());
    core::assert!(absent.name().is_none());
    core::assert!(absent.bytes().is_none());
    core::assert!(absent.fixed().is_none());
    core::assert!(projected(&absent).is_none());
    core::assert_eq!(absent.r#gen(), 0);
    core::assert!(absent.into_record().is_none());
}
