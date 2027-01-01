use ergonomics_reference::consumer::{process_batch_builder, Offset, Topic};

fn main() {
    let topic: Topic = "audit.events".parse().unwrap();
    let _ = process_batch_builder()
        .topic(&topic)
        .records(&[])
        .from_offset(Offset::from(0))
        .call();
}
