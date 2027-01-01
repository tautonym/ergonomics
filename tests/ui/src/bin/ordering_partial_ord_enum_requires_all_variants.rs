#[derive(PartialEq)]
struct NoOrder;
#[derive(ergonomics::PartialEq, ergonomics::PartialOrd)]
enum Key<T> {
    Ready,
    Data(T),
}
fn require_partial_order<T: PartialOrd>() {}
fn main() {
    require_partial_order::<Key<NoOrder>>();
}
