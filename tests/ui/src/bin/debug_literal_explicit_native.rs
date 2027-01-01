#[derive(ergonomics::Debug)]
#[debug(explicit)]
enum Value {
    #[debug(literal = "hidden")]
    Hidden(u8),
    Native(u8),
}
fn main() {}
