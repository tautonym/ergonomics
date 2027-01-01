#[derive(ergonomics::Debug)]
#[debug(named)]
enum Value {
    #[debug(literal = "hidden")]
    Hidden(u8),
}
fn main() {}
