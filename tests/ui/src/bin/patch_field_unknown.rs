#[derive(ergonomics::Patch)]
struct Model {
    #[patch(clone)]
    value: u8,
}
fn main() {}
