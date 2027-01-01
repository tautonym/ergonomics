//! Exact codes compose with borrowed matching under Rust 2024.

#![deny(warnings)]
#![forbid(unsafe_code)]

#[derive(ergonomics::EnumCode, ergonomics::Variants)]
#[code(display, from_str)]
pub enum Stage {
    #[code("waiting", alias = "pending")]
    #[variant(is)]
    Waiting,
    #[code("done")]
    #[variant(is)]
    Done,
}

pub const WAITING: &str = Stage::Waiting.as_str();

pub fn exercise() -> Result<bool, StageParseError> {
    let value: Stage = "pending".parse()?;
    let borrowed = &value;
    Ok(borrowed.is_waiting()
        && borrowed.as_str() == WAITING
        && Stage::parse_code("done").is_some_and(|stage| stage.is_done())
        && Stage::parse_code("DONE").is_none()
        && Stage::CODES == ["waiting", "done"])
}

pub fn write(writer: &mut dyn core::fmt::Write) -> core::fmt::Result {
    write!(writer, "{:>10}", Stage::Done)
}
