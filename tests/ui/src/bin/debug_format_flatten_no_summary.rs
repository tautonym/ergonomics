#[derive(ergonomics::Debug)]

struct Config {
    #[debug(flatten(value))]
    value: u8,
}
fn main() {}
