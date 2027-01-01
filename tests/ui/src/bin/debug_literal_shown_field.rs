#[derive(ergonomics::Debug)]
enum Value {
    #[debug(literal = "hidden")]
    Hidden(#[debug(show)] u8),
}
fn main() {}
