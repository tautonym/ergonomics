#[derive(ergonomics::Patch)]
struct Model {
    #[patch(name = first, name = second)]
    value: u8,
}
fn main() {}
