#[ergonomics::builder]
fn run(value: impl Iterator<Item = impl std::fmt::Display>) -> usize {
    value.count()
}
fn main() {}
