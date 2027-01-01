#[derive(ergonomics::Patch)]
#[patch(validate = Self::validate, error = ())]
struct Model {
    #[patch]
    value: u8,
}
impl Model {
    fn validate(self) -> Result<(), ()> {
        Ok(())
    }
}
fn main() {}
