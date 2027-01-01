#[derive(ergonomics::Patch)]
struct Model<ModelPatch> {
    #[patch]
    value: ModelPatch,
}
fn main() {}
