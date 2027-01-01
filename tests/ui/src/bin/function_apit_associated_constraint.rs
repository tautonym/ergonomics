struct Hidden;
#[ergonomics::builder]
fn run(values: impl Iterator<Item: std::fmt::Display>) -> usize {
    values.count()
}
fn main() {
    let _ = run_builder().values([Hidden].into_iter());
}
