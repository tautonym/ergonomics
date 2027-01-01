#[derive(ergonomics::Debug)]
struct Config {
    #[debug(rename = "type")]
    value: u8,
    r#type: u8,
}
fn main() {}
