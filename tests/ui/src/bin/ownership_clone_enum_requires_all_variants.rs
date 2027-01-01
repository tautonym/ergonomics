struct NoClone;

#[derive(ergonomics::Clone)]
enum Event<T> {
    Ready,
    Value(T),
}

fn main() {
    let value = Event::<NoClone>::Ready;
    let _ = Clone::clone(&value);
}
