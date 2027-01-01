#[ergonomics::builder]
fn run(values: impl Iterator<Item = u8>) -> usize {
    values.count()
}
fn main() {
    let _ = run_builder().values([7_u16].into_iter());
}
