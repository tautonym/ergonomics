#![deny(dead_code)]
#[derive(ergonomics::Debug)]
enum Value {
    #[debug(literal = "hidden")]
    Hidden { secret: u8 },
}
fn main() {
    let value = Value::Hidden { secret: 7 };
    let _ = format!("{value:#?}");
}
