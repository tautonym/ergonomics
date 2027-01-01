#[derive(ergonomics::Patch)]
struct Model {
    #[patch]
    label: Option<u8>,
    #[patch]
    clear_label: u8,
}
fn main() {}
