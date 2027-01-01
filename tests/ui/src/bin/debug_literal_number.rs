#[derive(ergonomics::Debug)]
enum Value {
    #[debug(literal = 7)]
    Hidden(u8),
}
fn main() {}
