#[derive(ergonomics::Debug)]
enum Value {
    #[debug(literal = "hidden", unquoted)]
    Hidden(u8),
}
fn main() {}
