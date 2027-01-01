#[ergonomics::builder]
async fn consume(input: String) -> usize {
    input.len()
}

fn main() {
    let _future = consume_builder().call();
}
