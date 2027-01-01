struct NoEquality;
#[derive(ergonomics::PartialEq)]
enum Key<T> {
    Ready,
    Value(T),
}
fn main() {
    let left = Key::<NoEquality>::Ready;
    let right = Key::<NoEquality>::Ready;
    let _ = left == right;
}
