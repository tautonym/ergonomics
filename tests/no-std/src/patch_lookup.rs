//! Keyed parsing stages ordinary core-only patches without a runtime adapter.

#![deny(warnings)]
#![forbid(unsafe_code)]

#[derive(ergonomics::Patch)]
#[patch(lookup(error = u8), validate = Self::validate, error = &'static str)]
pub struct Limits<'a, T: ?Sized, const N: usize> {
    context: &'a T,
    bytes: [u8; N],
    #[patch(key = "LIMIT", parse = Self::parse)]
    limit: u8,
    #[patch(key = "LABEL", parse = label)]
    label: Option<&'a str>,
}

impl<T: ?Sized, const N: usize> Limits<'_, T, N> {
    fn parse(_: &'static str, text: &str) -> Result<u8, u8> {
        text.parse().map_err(|_| 1)
    }

    fn validate(&self) -> Result<(), &'static str> {
        if self.limit == 0 {
            Err("zero")
        } else {
            Ok(())
        }
    }
}

fn label<'a>(_: &'static str, text: &str) -> Result<Option<&'a str>, u8> {
    match text {
        "clear" => Ok(None),
        "fixed" => Ok(Some("canonical")),
        _ => Err(2),
    }
}

pub fn exercise() -> bool {
    let mut calls = 0;
    let patch = match LimitsPatch::<str, 2>::try_from_lookup(|key| {
        calls += 1;
        Ok(Some(if key == "LIMIT" { "0" } else { "clear" }))
    }) {
        Ok(patch) => patch,
        Err(_) => return false,
    };
    let original = Limits {
        context: "retained",
        bytes: [3, 5],
        limit: 7,
        label: Some("old"),
    };
    let rejection = match patch.try_apply(original) {
        Err(rejection) => rejection,
        Ok(_) => return false,
    };
    let (original, patch, error) = rejection.into_parts();
    let updated = match patch.limit(11).try_apply(original) {
        Ok(updated) => updated,
        Err(_) => return false,
    };
    calls == 2
        && error == "zero"
        && updated.limit == 11
        && updated.label.is_none()
        && updated.context == "retained"
        && updated.bytes == [3, 5]
}
