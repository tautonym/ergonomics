use ergonomics_reference::validated_batch::Batch;
fn main() {
    let items;
    {
        let batch = Batch::new(vec![1]).unwrap();
        items = batch.items();
    }
    println!("{}", items[0]);
}
