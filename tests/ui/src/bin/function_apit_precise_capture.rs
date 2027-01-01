#[ergonomics::builder]
fn run(value: impl AsRef<str> + use<>) -> usize {
    value.as_ref().len()
}
fn main() {}
