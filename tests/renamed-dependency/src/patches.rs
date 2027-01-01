//! A renamed facade still supports generic patches and checked rejection types.

#![deny(warnings)]
#![forbid(unsafe_code)]

#[derive(ease::Patch)]
#[patch(name = Changes, validate = Self::validate, error = u8)]
pub struct Request<'a, T: ?Sized, const N: usize> {
    #[patch]
    attempts: u8,
    #[patch(name = tag)]
    label: Option<&'a str>,
    payload: &'a T,
    bytes: [u8; N],
}

impl<T: ?Sized, const N: usize> Request<'_, T, N> {
    fn validate(&self) -> Result<(), u8> {
        if self.attempts > 0 {
            Ok(())
        } else {
            Err(self.attempts)
        }
    }
}

pub fn exercise() -> bool {
    let original = Request {
        attempts: 2,
        label: Some("old"),
        payload: "borrowed",
        bytes: [7; 3],
    };
    let rejected: ChangesError<'_, str, 3, u8> =
        match Changes::new().attempts(0).clear_tag().try_apply(original) {
            Err(rejected) => rejected,
            Ok(_) => return false,
        };
    if rejected.original().label != Some("old") || rejected.patch().is_empty() {
        return false;
    }
    let (original, patch, error) = rejected.into_parts();
    let updated = match patch.attempts(3).try_apply(original) {
        Ok(updated) => updated,
        Err(_) => return false,
    };
    error == 0
        && updated.label.is_none()
        && updated.payload == "borrowed"
        && updated.bytes == [7; 3]
}
