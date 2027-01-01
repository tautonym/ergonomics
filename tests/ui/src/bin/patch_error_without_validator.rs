#[derive(ergonomics::Patch)]
#[patch(error = ())]
struct Model {
    #[patch]
    value: u8,
}
fn main() {}
