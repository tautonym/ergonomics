#[derive(PartialEq, Eq, PartialOrd)]
struct NoOrder;
#[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::PartialOrd, ergonomics::Ord)]
enum Key<T> {
    Ready,
    Data(T),
}
fn require_order<T: Ord>() {}
fn main() {
    require_order::<Key<NoOrder>>();
}
