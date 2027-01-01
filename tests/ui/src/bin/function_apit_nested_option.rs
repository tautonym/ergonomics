#[ergonomics::builder]
fn run(value: Option<impl AsRef<str>>) -> usize {
    value.map_or(0, |v| v.as_ref().len())
}
fn main() {}
