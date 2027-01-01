#[ergonomics::builder]
fn run<'input>(value: &'input impl AsRef<str>) -> usize {
    value.as_ref().len()
}
fn main() {}
