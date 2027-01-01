#[ergonomics::builder]
fn run(#[builder(default = "events")] value: impl AsRef<str>) -> usize {
    value.as_ref().len()
}
fn main() {}
