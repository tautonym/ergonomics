macro_rules! field_type {
    () => {
        u8
    };
}
#[derive(ergonomics::Default)]
#[default(builder)]
struct Settings {
    #[builder(default)]
    value: Option<field_type!()>,
}
fn main() {}
