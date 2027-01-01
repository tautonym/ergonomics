#[derive(ergonomics::Debug)]

struct Config {
    #[debug(redact, flatten(value))]
    value: u8,
}
fn main() {}
