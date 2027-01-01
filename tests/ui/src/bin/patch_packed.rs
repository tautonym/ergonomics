#[derive(ergonomics::Patch)]
#[repr(C, packed(2))]
struct Model {
    #[patch]
    value: u32,
}
fn main() {}
