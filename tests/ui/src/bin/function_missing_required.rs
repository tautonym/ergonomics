#[ergonomics::builder]
fn send(topic: String) -> String {
    topic
}

fn main() {
    let _ = send_builder().call();
}
