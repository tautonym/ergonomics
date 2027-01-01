//! Constructor aliases without allocation or implicit prelude names.
#![deny(warnings)]
#![forbid(unsafe_code)]

extern crate core;
extern crate ergonomics;

pub struct Result;
pub struct Option;
pub struct Into;

pub type Reply<'e, T> = core::result::Result<T, &'e core::primitive::str>;

pub struct Value<T>(pub T);

#[ergonomics::builder]
impl<T> Value<T> {
    #[builder]
    pub fn new<'e, U: core::convert::Into<T>>(
        value: U,
        error: core::option::Option<&'e core::primitive::str>,
    ) -> Reply<'e, Self> {
        match error {
            core::option::Option::Some(error) => core::result::Result::Err(error),
            core::option::Option::None => {
                core::result::Result::Ok(Self(core::convert::Into::into(value)))
            }
        }
    }
}

pub type FixedReply = core::result::Result<Fixed, core::primitive::u8>;
pub struct Fixed;

#[ergonomics::builder]
impl Fixed {
    #[builder]
    pub fn new() -> FixedReply {
        core::result::Result::Ok(Self)
    }
}

pub trait Family {
    type Reply<T>;
}

pub struct Errors;
impl Family for Errors {
    type Reply<T> = core::result::Result<T, core::primitive::u8>;
}

pub struct Projected(pub core::primitive::u8);

#[ergonomics::builder]
impl Projected {
    #[builder]
    pub fn new(value: core::primitive::u8) -> <Errors as Family>::Reply<Self> {
        core::result::Result::Ok(Self(value))
    }
}

pub mod no_prelude {
    #![no_implicit_prelude]

    extern crate core;
    extern crate ergonomics;
    pub type Reply<T> = core::result::Result<T, core::primitive::u8>;

    pub struct Anonymous(pub core::primitive::u16);

    #[ergonomics::builder]
    impl Anonymous {
        #[builder]
        pub fn new(value: impl core::convert::Into<core::primitive::u16>) -> Reply<Self> {
            core::result::Result::Ok(Self(core::convert::Into::into(value)))
        }
    }
}

pub mod one_parameter {
    extern crate core;
    extern crate ergonomics;

    pub type Result<T> = core::result::Result<T, core::primitive::u8>;
    pub struct Owner(pub core::primitive::u8);

    #[ergonomics::builder]
    impl Owner {
        #[builder]
        pub fn new(value: core::primitive::u8) -> Result<Self> {
            core::result::Result::Ok(Self(value))
        }
    }
}

pub fn exercise() -> core::primitive::bool {
    let value = Value::<core::primitive::u16>::builder::<core::primitive::u8>()
        .value(7)
        .build();
    let valid = match value {
        core::result::Result::Ok(value) => value.0 == 7,
        core::result::Result::Err(_) => false,
    };
    let projected = Projected::builder().value(8).build();
    let projected_valid = match projected {
        core::result::Result::Ok(value) => value.0 == 8,
        core::result::Result::Err(_) => false,
    };
    let anonymous = no_prelude::Anonymous::builder().value(9_u8).build();
    let anonymous_valid = match anonymous {
        core::result::Result::Ok(value) => value.0 == 9,
        core::result::Result::Err(_) => false,
    };
    let named = one_parameter::Owner::builder().value(10).build();
    let named_valid = match named {
        core::result::Result::Ok(value) => value.0 == 10,
        core::result::Result::Err(_) => false,
    };
    valid && projected_valid && anonymous_valid && named_valid && Fixed::builder().build().is_ok()
}
