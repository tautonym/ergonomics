#[derive(ergonomics::Default)]
#[default(builder)]
struct Settings {
    #[builder(unrecognized)]
    value: u8,
}
fn main() {}
