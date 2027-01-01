#[derive(ergonomics::Patch)]
struct Model {
    #[patch(name = apply)]
    value: u8,
}
fn main() {}
