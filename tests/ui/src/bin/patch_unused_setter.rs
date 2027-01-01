#![deny(unused_must_use)]
#[derive(ergonomics::Patch)]
struct Model {
    #[patch]
    value: u8,
}
fn main() {
    ModelPatch::new().value(3);
}
