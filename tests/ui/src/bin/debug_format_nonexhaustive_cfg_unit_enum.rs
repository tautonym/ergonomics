#[derive(ergonomics::Debug)]
#[debug(non_exhaustive)]
enum Config {
    Ready,
    #[cfg(any())]
    Data(u8),
}
fn main() {}
