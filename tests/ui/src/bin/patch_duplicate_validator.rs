#[derive(ergonomics::Patch)]
#[patch(validate = Self::first, validate = Self::second, error = ())]
struct Model {
    #[patch]
    value: u8,
}
fn main() {}
