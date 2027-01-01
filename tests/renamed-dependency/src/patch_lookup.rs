//! Renamed facades preserve exact lookup errors and typed optional replacements.

#![deny(warnings)]
#![forbid(unsafe_code)]

pub enum ReadError {
    Number,
    Label,
}

fn parse(_: &'static str, text: &str) -> Result<u8, ReadError> {
    text.parse().map_err(|_| ReadError::Number)
}

fn label(_: &'static str, text: &str) -> Result<Option<&'static str>, ReadError> {
    match text {
        "clear" => Ok(None),
        "fixed" => Ok(Some("canonical")),
        _ => Err(ReadError::Label),
    }
}

#[derive(ease::Patch)]
#[patch(name = Changes, lookup(error = ReadError))]
pub struct Config {
    #[patch(key = "COUNT", parse = parse)]
    count: u8,
    #[patch(key = "LABEL", parse = label)]
    label: Option<&'static str>,
    #[patch]
    manual: bool,
}

pub fn exercise() -> bool {
    let patch =
        match Changes::try_from_lookup(|key| Ok(Some(if key == "COUNT" { "23" } else { "clear" })))
        {
            Ok(patch) => patch,
            Err(_) => return false,
        };
    let updated = patch.manual(true).apply(Config {
        count: 3,
        label: Some("old"),
        manual: false,
    });
    updated.count == 23 && updated.label.is_none() && updated.manual
}

pub fn failed_lookup() -> bool {
    let result = Changes::try_from_lookup(|_| Err::<Option<&str>, _>(ReadError::Number));
    matches!(result, Err(ReadError::Number))
}
