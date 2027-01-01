#[derive(ergonomics::Patch)]
struct Model {
    #[patch]
    value: u8,
    protected: u8,
}
fn main() {
    let _ = ModelPatch::new().protected(3);
}
