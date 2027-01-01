#[ergonomics::builder]
fn run(value: impl AsRef<str>) -> usize {
    value.as_ref().len()
}
fn main() {
    let _ = run_builder().value("first").value("second");
}
