#[derive(ergonomics::Default)]
#[default(builder)]
struct Settings {
    #[builder(default)]
    value: [u8; {
        #[allow(unused)]
        let count = 1;
        count
    }],
}
fn main() {}
