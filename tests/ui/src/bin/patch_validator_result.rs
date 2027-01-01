#[derive(ergonomics::Patch)]
#[patch(validate = Self::validate, error = ())]
struct Model {
    #[patch]
    value: u8,
}
impl Model {
    fn validate(&self) -> Result<bool, ()> {
        Ok(self.value > 0)
    }
}
fn main() {}
