//! Edition-2024 raw identifiers and ordinary borrowed checked construction.

#![deny(warnings)]

fn check(value: &u8) -> Result<(), &'static str> {
    if *value == 0 { Err("zero") } else { Ok(()) }
}

#[derive(ergonomics::Validated, ergonomics::Value)]
#[validated(validate(check), error = &'static str)]
#[value(into_inner)]
pub struct Generation {
    r#gen: u8,
}

pub fn exercise(value: u8) -> Result<u8, GenerationRejection> {
    Ok(Generation::new(value)?.into_inner())
}

pub fn recover(rejection: GenerationRejection) -> (u8, &'static str) {
    rejection.into_parts()
}
