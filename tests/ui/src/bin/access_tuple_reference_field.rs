use ergonomics_reference::validated_batch::Batch;
fn main() {
    let batch = Batch::new(vec![1]).unwrap();
    let _ = batch.0;
}
