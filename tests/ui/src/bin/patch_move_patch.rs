#[derive(ergonomics::Patch)]
struct Model {
    #[patch]
    value: u8,
}
fn main() {
    let patch = ModelPatch::new().value(3);
    let _ = patch.apply(Model { value: 1 });
    let _ = patch.apply(Model { value: 2 });
}
