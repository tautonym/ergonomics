//! Patch storage, application, and recovery use core without a runtime crate path.

#![deny(warnings)]
#![forbid(unsafe_code)]

#[derive(ergonomics::Patch)]
pub struct Packet<'a, T: ?Sized, const N: usize> {
    #[patch]
    view: &'a T,
    #[patch]
    attempts: u8,
    #[patch]
    label: Option<&'a str>,
    bytes: [u8; N],
}

pub fn empty<T: ?Sized, const N: usize>() -> bool {
    let patch: PacketPatch<'_, T, N> = Default::default();
    patch.is_empty()
}

pub fn exercise() -> bool {
    let patch = PacketPatch::<str, 2>::new()
        .view("new")
        .attempts(3)
        .label("temporary")
        .clear_label();
    let value = patch.apply(Packet {
        view: "old",
        attempts: 1,
        label: Some("old label"),
        bytes: [4, 5],
    });
    value.view == "new" && value.attempts == 3 && value.label.is_none() && value.bytes == [4, 5]
}

#[derive(ergonomics::Patch)]
#[patch(validate = Self::validate, error = &'static str)]
pub struct Limit {
    #[patch]
    value: u8,
}

impl Limit {
    fn validate(&self) -> Result<(), &'static str> {
        if self.value > 0 {
            Ok(())
        } else {
            Err("zero")
        }
    }
}

pub fn recover() -> bool {
    let rejected = match LimitPatch::new().value(0).try_apply(Limit { value: 2 }) {
        Err(rejected) => rejected,
        Ok(_) => return false,
    };
    if rejected.error() != &"zero" || rejected.original().value != 2 {
        return false;
    }
    let (original, patch, _) = rejected.into_parts();
    matches!(patch.value(3).try_apply(original), Ok(value) if value.value == 3)
}
