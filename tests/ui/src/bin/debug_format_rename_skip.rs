#[derive(ergonomics::Debug)]

struct Config {
    #[debug(skip, rename = "label")]
    value: u8,
}
fn main() {}
