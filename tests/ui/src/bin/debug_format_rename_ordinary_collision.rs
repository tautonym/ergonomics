#[derive(ergonomics::Debug)]
struct Config {
    #[debug(rename = "count")]
    value: u8,
    count: u8,
}
fn main() {}
