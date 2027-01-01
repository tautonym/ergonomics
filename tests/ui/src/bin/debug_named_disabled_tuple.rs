#[derive(ergonomics::Debug)]
#[debug(named)]
enum Value {
    #[cfg(any())]
    Hidden(#[debug(skip)] u8),
    Ready,
}
fn main() {}
