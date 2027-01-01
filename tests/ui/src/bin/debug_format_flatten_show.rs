#[derive(ergonomics::Debug)]

struct Config {
    #[debug(show, flatten(value))]
    value: u8,
}
fn main() {}
