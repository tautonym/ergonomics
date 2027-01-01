#[derive(ergonomics::Debug)]
enum Value {
    #[debug(literal = "hidden")]
    Hidden(#[debug(redact, unquoted)] u8),
}
fn main() {}
