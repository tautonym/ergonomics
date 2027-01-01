#[ergonomics::builder]
fn dispatch(topic: String, handler: fn(String) -> usize) -> usize {
    handler(topic)
}

fn main() {
    let _ = dispatch_builder().call();
}
