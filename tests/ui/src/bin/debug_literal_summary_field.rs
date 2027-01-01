#[derive(ergonomics::Debug)]
enum Value {
    #[debug(literal = "hidden")]
    Hidden {
        #[debug(summary = missing, flatten(count))]
        secret: u8,
    },
}
fn main() {}
