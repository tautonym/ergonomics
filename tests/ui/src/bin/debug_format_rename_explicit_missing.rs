#[derive(ergonomics::Debug)]
#[debug(explicit)]
struct Config {
    #[debug(rename = "label")]
    value: u8,
}
fn main() {}
