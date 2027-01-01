#[derive(ergonomics::Value)]
#[value(as_ref)]
struct Value(String);
fn main() {
    let _ = Value(String::from("text")).into_inner();
}
