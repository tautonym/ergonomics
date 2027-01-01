macro_rules! context {
    () => {
        3
    };
}
fn identity(value: u8) -> u8 {
    value
}
#[derive(ergonomics::Default)]
#[default(builder)]
struct Settings {
    #[builder(default = identity(context!()))]
    value: u8,
}
fn main() {}
