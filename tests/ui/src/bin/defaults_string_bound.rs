#[derive(ergonomics::Default)]
#[default(bound = "T: Default")]
struct Value<T>(T);
fn main() {}
