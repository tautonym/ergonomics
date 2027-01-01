macro_rules! context {
    () => {
        3
    };
}
#[derive(ergonomics::Default)]
#[default(builder)]
struct Settings {
    #[builder(default = { fn local() -> u8 { context!() } local() })]
    value: u8,
}
fn main() {}
