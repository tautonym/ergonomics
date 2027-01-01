struct Opaque;
#[derive(ergonomics::Debug)]
#[debug(bound(T: core::fmt::Debug))]
struct Config<T> {
    #[debug(skip)]
    value: T,
}
fn main() {
    let _ = format!("{:?}", Config { value: Opaque });
}
