#[derive(ergonomics::Debug)]

struct Config {
    #[debug(rename = "one", rename = "two")]
    value: u8,
}
fn main() {}
