#[derive(ergonomics::Patch)]
#[patch(validate = Self::validate, error = ())]
struct Model {
    #[patch]
    value: u8,
}
impl Model {
    fn validate(&self) -> Result<(), ()> {
        if self.value > 0 {
            Ok(())
        } else {
            Err(())
        }
    }
}
fn main() {
    let _ = ModelPatch::new().value(0).apply(Model { value: 1 });
}
