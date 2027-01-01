#[derive(ergonomics::Debug)]
enum Value {
    #[debug(literal = "hidden")]
    Hidden {
        #[debug(omit)]
        secret: u8,
    },
}
fn main() {}
