#[ergonomics::builder]
fn run(value: impl AsRef<str>, count: usize) -> usize {
    value.as_ref().len() + count
}
fn main() {
    let _ = run_builder().value("events").call();
}
