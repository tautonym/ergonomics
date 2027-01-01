const MARKER: &str = "hidden";
#[derive(ergonomics::Debug)]
enum Value {
    #[debug(literal = MARKER)]
    Hidden(u8),
}
fn main() {}
