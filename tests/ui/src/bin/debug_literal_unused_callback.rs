#![deny(dead_code)]
fn summary(value: &u8) -> u8 {
    *value
}
#[derive(ergonomics::Debug)]
enum Value {
    #[debug(literal = "{summary}")]
    Hidden,
}
fn main() {
    let _ = format!("{:?}", Value::Hidden);
}
