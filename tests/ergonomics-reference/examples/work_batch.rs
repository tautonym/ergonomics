use ergonomics_reference::work_batch::WorkBatch;

fn main() {
    let mut batch = WorkBatch::new("emails", vec!["created", "updated", "deleted"]);
    println!("{}: {} jobs", batch.label(), batch.len());
    let first = batch.next().unwrap();
    let last = batch.next_back().unwrap();
    println!("first: {first}; last: {last}");
    println!("remaining: {:?}", batch.collect::<Vec<_>>());
}
