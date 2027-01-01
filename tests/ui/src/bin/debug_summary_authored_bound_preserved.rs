struct Opaque;
fn summarize<T>(_: &T) -> u8 {
    1
}
#[derive(ergonomics::Debug)]
#[debug(bound(T: core::fmt::Debug))]
struct Config<T> {
    #[debug(summary = summarize::<T>)]
    value: T,
}
fn main() {
    let _ = format!("{:?}", Config { value: Opaque });
}
