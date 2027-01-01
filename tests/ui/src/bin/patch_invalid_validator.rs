#[derive(ergonomics::Patch)]
#[patch(validate = |_: &Self| Ok(()), error = ())]
struct Model {
    #[patch]
    value: u8,
}
fn main() {}
