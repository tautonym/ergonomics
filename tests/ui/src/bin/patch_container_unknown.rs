#[derive(ergonomics::Patch)]
#[patch(transactional)]
struct Model {
    #[patch]
    value: u8,
}
fn main() {}
