#[derive(ergonomics::Patch)]
struct Model {
    #[patch]
    value: u8,
}
fn main() {
    let original = Model { value: 1 };
    let _ = ModelPatch::new().value(3).apply(original);
    drop(original);
}
