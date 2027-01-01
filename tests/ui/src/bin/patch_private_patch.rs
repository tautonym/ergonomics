mod private {
    #[derive(ergonomics::Patch)]
    struct Model {
        #[patch]
        value: u8,
    }
}
fn main() {
    let _ = private::ModelPatch::new();
}
