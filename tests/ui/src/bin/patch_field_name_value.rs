#[derive(ergonomics::Patch)]
struct Model {
    #[patch = "value"]
    value: u8,
}
fn main() {}
