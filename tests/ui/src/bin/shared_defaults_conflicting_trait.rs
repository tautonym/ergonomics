#[derive(ergonomics::Default)]
#[default(builder)]
struct Settings {
    #[default(3)]
    #[builder(default)]
    value: u8,
}
fn main() {}
