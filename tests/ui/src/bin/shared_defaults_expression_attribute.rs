#[derive(ergonomics::Default)]
#[default(builder)]
struct Settings {
    #[builder(default = { #[allow(unused)] let value = 3; value })]
    value: u8,
}
fn main() {}
