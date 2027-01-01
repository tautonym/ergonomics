//! Debug output uses core without allocation or a Debug bound on secrets.

#![deny(warnings)]
#![forbid(unsafe_code)]

pub struct Opaque;

#[derive(ergonomics::Debug)]
#[debug(explicit)]
pub struct Snapshot<'a, T: ?Sized, const N: usize> {
    #[debug(show)]
    pub bytes: &'a [u8; N],
    #[debug(redact)]
    pub context: &'a T,
}

#[derive(ergonomics::Debug)]
pub struct Secret<T: ?Sized>(#[debug(redact)] pub T);

pub fn write(writer: &mut impl core::fmt::Write) -> core::fmt::Result {
    let bytes = [1, 2, 3];
    let opaque = [Opaque, Opaque];
    let snapshot: Snapshot<'_, [Opaque], 3> = Snapshot {
        bytes: &bytes,
        context: &opaque,
    };
    let owned = Secret([Opaque, Opaque]);
    let secret: &Secret<[Opaque]> = &owned;
    write!(writer, "{snapshot:?}; {secret:#?}")
}

trait PrivatePolicy: core::fmt::Debug {}
impl PrivatePolicy for u8 {}

#[derive(ergonomics::Debug)]
#[debug(bound(T: PrivatePolicy))]
struct BoundOverride<T>(T);

pub fn write_override(writer: &mut impl core::fmt::Write) -> core::fmt::Result {
    let value = BoundOverride(7_u8);
    write!(writer, "{value:?}: {}", value.0)
}
