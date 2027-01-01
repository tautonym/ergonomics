#[derive(ergonomics::Debug)]
enum Value {
    #[debug(literal = "first", literal = "second")]
    Hidden(u8),
}
fn main() {}
