mod model {
    #[derive(ergonomics::Patch)]
    pub struct Model {
        #[patch]
        value: u8,
    }
}
fn main() {
    let mut patch = model::ModelPatch::new();
    patch.__ergonomics_field_0 = Some(3);
}
