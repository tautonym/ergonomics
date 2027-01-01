#[derive(ergonomics::Default)]
#[default(builder)]
struct Settings {
    #[builder(required, default = 5)]
    value: u8,
}
fn main() {}
