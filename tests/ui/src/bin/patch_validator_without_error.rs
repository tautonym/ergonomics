#[derive(ergonomics::Patch)]
#[patch(validate = Self::validate)]
struct Model {
    #[patch]
    value: u8,
}
fn main() {}
