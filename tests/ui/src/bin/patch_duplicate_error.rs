#[derive(ergonomics::Patch)]
#[patch(validate = Self::validate, error = (), error = u8)]
struct Model {
    #[patch]
    value: u8,
}
fn main() {}
