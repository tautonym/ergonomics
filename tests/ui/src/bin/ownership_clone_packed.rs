#[derive(ergonomics::Clone)]
#[repr(C, packed(2))]
struct Packed {
    tag: u8,
    value: u32,
}

fn main() {}
