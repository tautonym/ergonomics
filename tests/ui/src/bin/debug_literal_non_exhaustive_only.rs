#[derive(ergonomics::Debug)]
#[debug(non_exhaustive)]
enum Value {
    #[debug(literal = "hidden")]
    Hidden { secret: u8 },
}
fn main() {}
