#[ergonomics::builder]
fn run(#[builder(into)] value: impl AsRef<str>) -> usize {
    value.as_ref().len()
}
fn main() {}
