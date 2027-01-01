#[derive(ergonomics::Patch)]
struct Model<#[deprecated] T> {
    #[patch]
    value: T,
}
fn main() {}
