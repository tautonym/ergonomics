//! Predicate selection, inference, and tuple positions follow active fields.

#![no_implicit_prelude]

extern crate core;
extern crate ease;

#[derive(ease::Validate)]
#[validate(error = &'static str)]
pub struct Limits {
    #[validate(predicate = |value| *value > 0, error = "base")]
    pub base: u8,
    #[cfg(feature = "telemetry")]
    #[validate(predicate = |value| *value > 0, error = "samples")]
    pub samples: u8,
    #[cfg_attr(
        feature = "compression",
        validate(predicate = |value| value[0] != 0, error = "bytes")
    )]
    pub bytes: [u8; 2],
    #[cfg(any())]
    #[validate(predicate = missing_predicate, error = MissingError)]
    pub unavailable: MissingType,
}

#[derive(ease::Validate)]
#[validate(error = &'static str)]
pub struct Tuple(
    #[cfg(feature = "telemetry")] pub u8,
    #[validate(predicate = |value| *value > 0, error = "tuple")] pub u8,
);

#[derive(ease::Validate)]
#[validate(error = ())]
pub struct Generic<__ErgonomicsValidationValue> {
    pub payload: __ErgonomicsValidationValue,
    #[validate(predicate = |value| !value.is_empty(), error = ())]
    pub bytes: [u8; 2],
}
