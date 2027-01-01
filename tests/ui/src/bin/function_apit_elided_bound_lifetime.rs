#[ergonomics::builder]
fn run(values: impl Iterator<Item = &str>) -> usize {
    values.count()
}
fn main() {}
