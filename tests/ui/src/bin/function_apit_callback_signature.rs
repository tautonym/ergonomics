#[ergonomics::builder]
fn run(apply: impl FnOnce(u8) -> usize) -> usize {
    apply(7)
}
fn main() {
    let _ = run_builder().apply(|value: String| value.len());
}
