#[derive(ergonomics::Default, ergonomics::Builder)]
#[default(builder)]
struct Settings {
    #[builder(required)]
    value: Option<u8>,
}
fn main() {
    let _ = Settings::builder().build();
}
