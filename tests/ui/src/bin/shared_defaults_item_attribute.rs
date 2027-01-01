#[derive(ergonomics::Default)]
#[default(builder)]
struct Settings {
    #[builder(default = { #[derive(Clone)] struct Local; 3 })]
    value: u8,
}
fn main() {}
