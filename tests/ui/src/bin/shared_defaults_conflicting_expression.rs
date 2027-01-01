#[derive(ergonomics::Default)]
#[default(builder)]
struct Settings {
    #[default(3)]
    #[builder(default = 5)]
    value: u8,
}
fn main() {}
