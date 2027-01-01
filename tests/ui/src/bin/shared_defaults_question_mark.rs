#[derive(ergonomics::Default)]
#[default(builder)]
struct Settings {
    #[builder(default = Result::<u8, ()>::Ok(3)?)]
    value: u8,
}
fn main() {}
