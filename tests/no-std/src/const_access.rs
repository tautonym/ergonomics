//! Const access with an unsized referent and no standard library.

#[derive(ergonomics::Access, ergonomics::Clone, ergonomics::Copy)]
pub struct PacketView<'a, T: ?Sized, const N: usize> {
    #[get(copy, const_fn, receiver = self)]
    context: &'a T,
    #[get(copy, const_fn)]
    payload: &'a [u8; N],
    #[get(const_fn)]
    priority: u8,
}

pub const fn inspect<'a, T: ?Sized, const N: usize>(
    packet: PacketView<'a, T, N>,
) -> (&'a T, &'a [u8; N], u8) {
    (packet.context(), packet.payload(), *packet.priority())
}

const PACKET: PacketView<'static, str, 3> = PacketView {
    context: "audit",
    payload: &[1, 2, 3],
    priority: 7,
};

pub const OBSERVED: (&str, &[u8; 3], u8) = inspect(PACKET);
const _: () = assert!(OBSERVED.2 == 7);
