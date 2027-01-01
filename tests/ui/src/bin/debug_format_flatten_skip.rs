#[derive(ergonomics::Debug)]

struct Config {
    #[debug(skip, flatten(value))]
    value: u8,
}
fn main() {}
