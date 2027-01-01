#[derive(ergonomics::Debug)]
#[debug(non_exhaustive)]
enum Value {
    #[debug(literal = "hidden")]
    Hidden(u8),
    Ready,
}
fn main() {}
