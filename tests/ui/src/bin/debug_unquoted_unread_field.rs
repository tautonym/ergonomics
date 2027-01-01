#![deny(dead_code)]
#[derive(ergonomics::Debug)]
struct Value {
    #[debug(redact, unquoted)]
    secret: u8,
}
fn main() {
    println!("{:?}", Value { secret: 1 });
}
