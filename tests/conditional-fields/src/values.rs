#[cfg(feature = "compression")]
pub type Word = u16;
#[cfg(not(feature = "compression"))]
pub type Word = u8;

#[derive(ease::Value, ease::Display)]
#[value(from, as_ref, into_inner)]
#[cfg_attr(feature = "compression", display("wide={wide}"))]
#[cfg_attr(not(feature = "compression"), display("small={small}"))]
pub struct Count {
    #[cfg(feature = "compression")]
    pub wide: Word,
    #[cfg(not(feature = "compression"))]
    pub small: Word,
}

#[derive(ease::Debug, ease::Validated, ease::Value, ease::Display)]
#[validated(validate(positive), error = &'static str)]
#[value(try_from = Self::new, error = PositiveRejection, as_ref, into_inner)]
#[display(transparent)]
pub struct Positive(
    #[cfg(feature = "compression")] Word,
    #[cfg(not(feature = "compression"))] Word,
);

pub fn positive(value: &Word) -> Result<(), &'static str> {
    if *value == 0 { Err("zero") } else { Ok(()) }
}

#[derive(ease::Debug, ease::Error)]
pub enum Failure {
    #[cfg_attr(feature = "telemetry", error("code {code} in {context}"))]
    #[cfg_attr(not(feature = "telemetry"), error("code {code}"))]
    Code {
        #[cfg(feature = "telemetry")]
        context: &'static str,
        code: u8,
    },
    #[error("parse: {0}")]
    Parse(
        #[cfg(feature = "compression")]
        #[from]
        core::num::ParseIntError,
        #[cfg(not(feature = "compression"))]
        #[from]
        core::num::ParseIntError,
    ),
    #[cfg(feature = "telemetry")]
    #[error("metrics unavailable")]
    Metrics,
    #[cfg(any())]
    #[error("{not_a_field}")]
    Removed,
}
