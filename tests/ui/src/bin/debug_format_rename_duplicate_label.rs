#[derive(ergonomics::Debug)]
struct Config {
    #[debug(rename = "same")]
    first: u8,
    #[debug(rename = "same")]
    second: u8,
}
fn main() {}
