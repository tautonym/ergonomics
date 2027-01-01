#[ergonomics::builder]
fn run(value: impl AsRef<str>) -> usize {
    value.as_ref().len()
}
fn main() {
    let builder = run_builder().value("events");
    let _ = builder.call();
    let _ = builder.call();
}
