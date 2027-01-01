mod hidden {
    #[derive(ergonomics::Value)]
    #[value(into_inner)]
    struct Value(u8);
    pub fn make() -> Value { Value(1) }
}
fn main() {
    let _ = hidden::make().into_inner();
}
