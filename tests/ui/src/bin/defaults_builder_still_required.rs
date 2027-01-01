#[derive(ergonomics::Default, ergonomics::Builder)]
struct Value {
    #[default(3)]
    count: u8,
}
fn main() {
    let _ = Value::builder().build();
}
