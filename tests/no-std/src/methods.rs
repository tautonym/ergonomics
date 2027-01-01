//! Inherent method syntax uses core Rust with no standard library dependency.

#![deny(warnings)]
#![forbid(unsafe_code)]

pub struct Packet {
    bytes: [u8; 4],
    used: usize,
}

#[ergonomics::method]
pub const fn len(packet: &Packet) -> usize {
    packet.used
}

#[ergonomics::method]
pub const fn is_empty(packet: &Packet) -> bool {
    packet.used == 0
}

#[ergonomics::method]
pub const fn append(packet: &mut Packet, value: u8) {
    packet.bytes[packet.used] = value;
    packet.used += 1;
}

#[ergonomics::method]
pub const fn finish(packet: Packet) -> [u8; 4] {
    packet.bytes
}

#[ergonomics::method(name = named_bytes)]
pub fn selected<'packet>(packet: &'packet Packet, key: &str) -> Option<&'packet [u8]> {
    (key == "bytes").then_some(&packet.bytes[..packet.used])
}

#[ergonomics::method]
pub fn tagged<T, const N: usize>(
    packet: &Packet,
    tag: T,
    extra: impl Into<u16>,
) -> (T, usize, u16) {
    (tag, packet.used + N, extra.into())
}

pub const ENCODED: [u8; 4] = {
    let mut packet = Packet {
        bytes: [0; 4],
        used: 0,
    };
    packet.append(7);
    assert!(!packet.is_empty() && packet.len() == 1);
    packet.finish()
};

pub fn exercise() -> bool {
    let mut packet = Packet {
        bytes: [0; 4],
        used: 0,
    };
    append(&mut packet, 11);
    let exact: fn(&Packet) -> usize = Packet::len;
    let (tag, count, extra) = packet.tagged::<_, 3>("core", 5_u8);
    exact(&packet) == len(&packet)
        && packet.named_bytes("bytes") == selected(&packet, "bytes")
        && tag == "core"
        && count == 4
        && extra == 5
        && ENCODED == [7, 0, 0, 0]
}
