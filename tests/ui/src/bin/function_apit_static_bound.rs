#[ergonomics::builder]
fn run(value: impl AsRef<str> + 'static) -> usize {
    value.as_ref().len()
}
fn main() {
    let text = String::from("events");
    let _ = run_builder().value(text.as_str()).call();
}
