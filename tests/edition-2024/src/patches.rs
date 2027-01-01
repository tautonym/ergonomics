//! Rust 2024 preserves raw identifiers, nested options, and owned recovery.

#![deny(warnings)]
#![forbid(unsafe_code)]

#[derive(ergonomics::Patch)]
#[patch(validate = Self::validate, error = ())]
pub struct Settings<'a> {
    #[patch]
    r#gen: u8,
    #[patch]
    nested: Option<Option<&'a str>>,
    retained: &'a [u8],
}

impl Settings<'_> {
    fn validate(&self) -> Result<(), ()> {
        if self.r#gen > 0 { Ok(()) } else { Err(()) }
    }
}

pub fn exercise() -> bool {
    let original = Settings {
        r#gen: 1,
        nested: Some(Some("old")),
        retained: b"bytes",
    };
    let rejected = match SettingsPatch::new()
        .r#gen(0)
        .nested(None)
        .try_apply(original)
    {
        Err(rejected) => rejected,
        Ok(_) => return false,
    };
    if rejected.original().nested != Some(Some("old")) {
        return false;
    }
    let (original, patch, ()) = rejected.into_parts();
    let accepted = match patch.r#gen(2).try_apply(original) {
        Ok(accepted) => accepted,
        Err(_) => return false,
    };
    accepted.r#gen == 2 && accepted.nested == Some(None) && accepted.retained == b"bytes"
}
