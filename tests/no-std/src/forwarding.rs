//! Grouped field forwarding without a standard library or runtime dependency.

#![deny(warnings)]
#![forbid(unsafe_code)]

#[derive(ergonomics::Clone, ergonomics::Copy)]
struct Fields<'a, T: ?Sized, const N: usize> {
    context: &'a T,
    payload: &'a [u8; N],
    generation: u16,
}

#[derive(ergonomics::Clone, ergonomics::Copy)]
pub struct Packet<'a, T: ?Sized, const N: usize> {
    fields: Fields<'a, T, N>,
}

#[ergonomics::forward(fields = fields, copy)]
impl<'a, T: ?Sized, const N: usize> Packet<'a, T, N> {
    pub const fn context(self) -> &'a T;

    pub const fn payload(&self) -> &'a [u8; N];

    pub const fn generation(&self) -> u16;
}

#[ergonomics::forward(fields = fields, borrow)]
impl<'a, T: ?Sized, const N: usize> Packet<'a, T, N> {
    #[forward(field = generation)]
    pub const fn generation_ref(&self) -> &u16;
}

const PACKET: Packet<'static, str, 3> = Packet {
    fields: Fields {
        context: "events",
        payload: &[1, 2, 3],
        generation: 7,
    },
};

pub const OBSERVED: (&str, &[u8; 3], u16) =
    (PACKET.context(), PACKET.payload(), *PACKET.generation_ref());
const _: () = assert!(PACKET.generation() == 7 && OBSERVED.2 == 7);
