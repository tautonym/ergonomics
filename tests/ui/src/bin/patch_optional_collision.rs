#[derive(ergonomics::Patch)]
struct Model {
    #[patch]
    label: Option<u8>,
    #[patch]
    maybe_label: u8,
}
fn main() {}
