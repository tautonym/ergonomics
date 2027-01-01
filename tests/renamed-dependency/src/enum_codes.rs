//! The generated output needs neither the facade name nor implicit imports.

#![no_implicit_prelude]
#![deny(warnings)]
#![forbid(unsafe_code)]

extern crate core;
extern crate ease;

#[derive(ease::EnumCode)]
#[code(display, from_str)]
pub enum Mode {
    #[code("ready", alias = "r")]
    Some,
    #[code("stopped")]
    None,
    #[code("failed")]
    Err,
}

pub const READY: &str = Mode::Some.as_str();

pub fn exercise() -> core::result::Result<bool, ModeParseError> {
    let value = <Mode as core::str::FromStr>::from_str("r")?;
    core::result::Result::Ok(
        value.as_str() == READY
            && Mode::CODES == ["ready", "stopped", "failed"]
            && core::matches!(Mode::parse_code("Ready"), core::option::Option::None),
    )
}

pub fn write(writer: &mut dyn core::fmt::Write) -> core::fmt::Result {
    core::write!(writer, "{}", Mode::None)
}

pub fn error_source(
    error: &ModeParseError,
) -> core::option::Option<&(dyn core::error::Error + 'static)> {
    core::error::Error::source(error)
}
