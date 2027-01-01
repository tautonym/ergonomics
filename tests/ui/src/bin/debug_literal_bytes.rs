#[derive(ergonomics::Debug)]
enum Value {
    #[debug(literal = b"hidden")]
    Hidden(u8),
}
fn main() {}
