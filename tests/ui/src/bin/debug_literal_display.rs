#[derive(ergonomics::Debug)]
#[debug(display)]
enum Value {
    #[debug(literal = "hidden")]
    Hidden(u8),
}
fn main() {}
