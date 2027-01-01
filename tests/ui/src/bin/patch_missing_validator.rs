#[derive(ergonomics::Patch)]
#[patch(validate = missing_validator, error = ())]
struct Model {
    #[patch]
    value: u8,
}
fn main() {}
