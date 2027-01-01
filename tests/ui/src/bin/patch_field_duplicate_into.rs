#[derive(ergonomics::Patch)]
struct Model {
    #[patch(into, into)]
    value: String,
}
fn main() {}
