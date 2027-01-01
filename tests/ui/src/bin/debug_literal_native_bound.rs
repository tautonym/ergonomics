struct Opaque;
#[derive(ergonomics::Debug)]
enum Value<T> {
    #[debug(literal = "hidden")]
    Hidden(T),
    Native(T),
}
fn main() {
    let value = Value::Hidden(Opaque);
    let _ = format!("{value:?}");
}
