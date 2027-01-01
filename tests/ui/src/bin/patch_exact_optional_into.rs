#[derive(ergonomics::Patch)]
struct Model {
    #[patch(into)]
    label: Option<String>,
}
fn main() {
    let _ = ModelPatch::new().maybe_label(Some("not converted"));
}
