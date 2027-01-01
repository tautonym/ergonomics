#[derive(ergonomics::Debug)]
enum Value {
    #[debug(literal = "hidden")]
    Hidden {
        #[debug(rename = "private")]
        secret: u8,
    },
}
fn main() {}
