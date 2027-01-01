macro_rules! failure_type {
    () => {
        ()
    };
}
#[derive(ergonomics::Patch)]
#[patch(validate = Self::validate, error = failure_type!())]
struct Model {
    #[patch]
    value: u8,
}
fn main() {}
