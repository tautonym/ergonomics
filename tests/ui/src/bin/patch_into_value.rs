#[derive(ergonomics::Patch)]
struct Model {
    #[patch(into = true)]
    value: String,
}
fn main() {}
