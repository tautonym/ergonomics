#[derive(ergonomics::Patch)]
struct Model<'a> {
    #[patch]
    value: &'a str,
}
fn escape() -> Model<'static> {
    let local = String::from("borrowed");
    ModelPatch::new()
        .value(&local)
        .apply(Model { value: "original" })
}
fn main() {
    let _ = escape();
}
