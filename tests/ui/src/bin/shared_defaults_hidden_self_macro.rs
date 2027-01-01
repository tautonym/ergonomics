macro_rules! context {
    () => {
        Self::VALUE
    };
}
#[derive(ergonomics::Default, ergonomics::Builder)]
#[default(builder)]
struct Settings {
    #[builder(default = context!())]
    value: u8,
}
impl Settings {
    const VALUE: u8 = 3;
}
impl<State> SettingsBuilder<State> {
    const VALUE: u8 = 5;
}
fn main() {}
