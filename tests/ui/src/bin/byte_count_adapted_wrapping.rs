use ergonomics_reference::adoption::byte_count::adapted::ByteCount;

fn main() {
    let _ = ByteCount::new(1).wrapping_sub(ByteCount::new(2));
}
