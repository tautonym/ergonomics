#[derive(ergonomics::Default, ergonomics::Builder)]
#[default(builder)]
struct Settings {
    #[default(3)]
    count: u8,
}
fn main() {
    let _ = Settings::builder().build();
}
