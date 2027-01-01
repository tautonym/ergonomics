macro_rules! item {
    () => {
        u8
    };
}
#[ergonomics::builder]
fn run(value: impl Iterator<Item = item!()>) -> usize {
    value.count()
}
fn main() {}
