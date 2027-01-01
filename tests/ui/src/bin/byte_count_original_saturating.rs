use ergonomics_reference::adoption::byte_count::original::ByteCount;

fn main() {
    let _ = ByteCount::new(1).saturating_add(ByteCount::new(2));
}
