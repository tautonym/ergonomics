#[derive(ergonomics::Patch)]
struct Model {
    #[patch(name = replace)]
    first: u8,
    #[patch(name = replace)]
    second: u8,
}
fn main() {}
