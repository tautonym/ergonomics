//! Checked construction uses core and needs no allocation or runtime facade.

#[derive(Debug, ergonomics::Error)]
#[error("zero byte")]
pub struct Zero;

fn nonzero(value: &u8) -> Result<(), Zero> {
    if *value == 0 {
        Err(Zero)
    } else {
        Ok(())
    }
}

#[derive(ergonomics::Validated, ergonomics::Value)]
#[validated(validate(nonzero), error = Zero)]
#[value(try_from = Self::new, error = ByteRejection, into_inner)]
pub struct Byte(u8);

pub fn construct(value: u8) -> Result<u8, ByteRejection> {
    Ok(Byte::try_from(value)?.into_inner())
}

pub fn source(error: &ByteRejection) -> Option<&(dyn core::error::Error + 'static)> {
    core::error::Error::source(error)
}

fn trim(value: &str) -> &str {
    value.trim_ascii()
}

fn checked<'a>(value: &&'a str) -> Result<(), &'a str> {
    if value.is_empty() {
        Err(*value)
    } else {
        Ok(())
    }
}

#[derive(ergonomics::Validated, ergonomics::Value)]
#[validated(normalize(trim), validate(checked), error = &'a str)]
#[value(into_inner)]
pub struct Text<'a>(&'a str);

pub fn text(value: &str) -> Result<&str, TextRejection<'_>> {
    Ok(Text::new(value)?.into_inner())
}

pub fn recover<'a>(error: TextRejection<'a>) -> (&'a str, &'a str) {
    error.into_parts()
}
