#[derive(ergonomics::Value)]
#[value(as_ref)]
struct Value(#[value(into_inner)] String);
fn main() {}
