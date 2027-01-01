#[ergonomics::builder]
fn run<T>(value: impl Into<T>) -> T {
    value.into()
}
fn main() {
    let _ = run_builder::<u16, u8>();
}
