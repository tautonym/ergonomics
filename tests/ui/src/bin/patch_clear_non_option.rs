#[derive(ergonomics::Patch)]
struct Model {
    #[patch]
    value: u8,
}
fn main() {
    let _ = ModelPatch::new().clear_value();
}
