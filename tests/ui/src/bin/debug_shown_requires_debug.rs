struct NoDebug;
#[derive(ergonomics::Debug)]
struct Value {
    shown: NoDebug,
}
fn main() {
    let _ = Value { shown: NoDebug };
}
