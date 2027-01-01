#[derive(ergonomics::Default)]
#[default(builder)]
struct Settings {
    #[builder(default, default = 5)]
    value: u8,
}
fn main() {}
