#[derive(ergonomics::Debug)]
enum Value {
    #[debug(literal)]
    Hidden(u8),
}
fn main() {}
