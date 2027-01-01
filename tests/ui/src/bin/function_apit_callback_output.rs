#[ergonomics::builder]
fn run(apply: impl FnOnce() -> u8) -> u8 {
    apply()
}
fn main() {
    let _ = run_builder().apply(|| "wrong");
}
