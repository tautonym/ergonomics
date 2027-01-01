#[derive(ergonomics::Default)]
#[default(builder)]
struct Settings {
    #[builder(default = (|| self.value)())]
    value: u8,
}
fn main() {}
