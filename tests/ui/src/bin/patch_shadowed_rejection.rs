#[derive(ergonomics::Patch)]
#[patch(validate = Self::validate, error = ())]
struct Model<ModelPatchError> {
    #[patch]
    value: ModelPatchError,
}
fn main() {}
