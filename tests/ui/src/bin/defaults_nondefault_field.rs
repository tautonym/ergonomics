struct Missing;
#[derive(ergonomics::Default)]
struct Value(Missing);
fn main() {
    let _ = Value::default();
}
