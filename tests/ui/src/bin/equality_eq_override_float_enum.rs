#[derive(ergonomics::PartialEq, ergonomics::Eq)]
#[eq(bound())]
enum Key {
    Ready,
    Value(f64),
}
fn main() {
    let _ = Key::Ready;
}
