//! Generic associated constructors without allocation or an implicit prelude.
#![deny(warnings)]
#![forbid(unsafe_code)]

extern crate core;
extern crate ergonomics;

pub struct Option;
pub struct Result;
pub struct Into;
pub struct Set;
pub struct Missing;

pub struct Batch<'owner, T, const MAX: core::primitive::usize> {
    pub label: &'owner core::primitive::str,
    pub first: T,
    pub count: core::primitive::usize,
}

#[ergonomics::builder]
impl<'owner, T: core::default::Default, const MAX: core::primitive::usize> Batch<'owner, T, MAX> {
    #[builder]
    pub fn new<'input, U, const N: core::primitive::usize>(
        label: &'owner core::primitive::str,
        values: [U; N],
        note: &'input core::primitive::str,
    ) -> Self
    where
        U: core::convert::Into<T>,
    {
        let mut values = core::iter::IntoIterator::into_iter(values);
        let first = match core::iter::Iterator::next(&mut values) {
            core::option::Option::Some(value) => core::convert::Into::into(value),
            core::option::Option::None => core::default::Default::default(),
        };
        Self {
            label,
            first,
            count: N + MAX + note.len(),
        }
    }
}

pub struct Checked(pub core::primitive::u8);

#[ergonomics::builder]
impl Checked {
    #[builder]
    pub fn new<E: core::convert::From<core::primitive::u8>>(
        value: core::primitive::u8,
    ) -> core::result::Result<Self, E> {
        if value == 0 {
            core::result::Result::Err(E::from(value))
        } else {
            core::result::Result::Ok(Self(value))
        }
    }
}

pub mod no_prelude {
    #![no_implicit_prelude]

    extern crate core;
    extern crate ergonomics;

    pub struct Option;
    pub struct Result;
    pub struct Into;
    pub struct Set;
    pub struct Missing;

    pub struct Factory(pub core::primitive::usize);

    #[ergonomics::builder]
    impl Factory {
        #[builder]
        pub fn new<T, const N: core::primitive::usize>() -> Self
        where
            T: core::default::Default + core::convert::Into<core::primitive::usize>,
        {
            let value = <T as core::default::Default>::default();
            Self(core::convert::Into::into(value) + N)
        }
    }

    pub struct Named(pub core::primitive::usize);

    #[ergonomics::builder]
    impl Named {
        #[builder]
        pub fn new<T>(
            value: impl core::convert::Into<T>,
            measure: impl core::ops::FnOnce(T) -> core::primitive::usize,
        ) -> Self {
            Self(measure(core::convert::Into::into(value)))
        }
    }

    pub struct Opaque;

    #[ergonomics::builder]
    impl Opaque {
        #[builder]
        pub fn new<'input, T: core::convert::AsRef<core::primitive::str> + ?core::marker::Sized>(
            value: &'input T,
            accepted: core::primitive::bool,
        ) -> core::result::Result<Self, impl core::fmt::Display + 'input> {
            if accepted {
                core::result::Result::Ok(Self)
            } else {
                core::result::Result::Err(core::convert::AsRef::as_ref(value))
            }
        }
    }
}

pub fn exercise() -> core::primitive::bool {
    let batch = Batch::<core::primitive::u16, 4>::builder::<core::primitive::u8, 2>()
        .note("x")
        .values([6, 9])
        .label("input")
        .build();
    let factory = no_prelude::Factory::builder::<core::primitive::u8, 3>().build();
    let named = no_prelude::Named::builder::<core::primitive::u16>()
        .value(5_u8)
        .measure(|value| {
            <core::primitive::usize as core::convert::From<core::primitive::u16>>::from(value)
        })
        .build();
    let checked = Checked::builder::<core::primitive::u16>().value(8).build();
    let valid = match checked {
        core::result::Result::Ok(value) => value.0 == 8,
        core::result::Result::Err(_) => false,
    };
    let opaque = no_prelude::Opaque::builder::<core::primitive::str>()
        .value("borrowed")
        .accepted(true)
        .build();
    let opaque_valid = opaque.is_ok();
    batch.label == "input"
        && batch.first == 6
        && batch.count == 7
        && factory.0 == 3
        && named.0 == 5
        && valid
        && opaque_valid
}
