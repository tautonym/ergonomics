//! Code lookup and standard adapters need only core.

#![deny(warnings)]
#![forbid(unsafe_code)]

#[derive(ergonomics::EnumCode)]
#[code(display, from_str)]
pub enum Mode<const N: usize = 2>
where
    [(); N]: Sized,
{
    #[code("required", alias = "r")]
    Required,
    #[code("optional")]
    Optional,
}

pub const REQUIRED: &str = Mode::<4>::Required.as_str();
pub const CODES: &[&str] = Mode::<3>::CODES;

pub fn exercise() -> Result<bool, ModeParseError> {
    let value: Mode<8> = "r".parse()?;
    Ok(value.as_str() == REQUIRED
        && CODES == ["required", "optional"]
        && Mode::<8>::parse_code("REQUIRED").is_none())
}

pub fn write(writer: &mut dyn core::fmt::Write) -> core::fmt::Result {
    write!(writer, "{:>10.4}", Mode::<8>::Required)
}

pub fn error_source(error: &ModeParseError) -> Option<&(dyn core::error::Error + 'static)> {
    core::error::Error::source(error)
}
