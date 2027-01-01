#[ergonomics::builder]
fn send(value: u8) -> u8 {
    value
}

fn main() {
    let _ = send_builder().value(1).value(2).call();
}
