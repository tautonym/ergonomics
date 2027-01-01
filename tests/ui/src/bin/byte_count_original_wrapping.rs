use ergonomics_reference::adoption::byte_count::original::ByteCount;

fn main() {
    let _ = ByteCount::new(1).wrapping_sub(ByteCount::new(2));
}
