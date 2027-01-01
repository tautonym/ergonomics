#[derive(ergonomics::Patch)]
#[patch(lookup(error = u8))]
struct Config {
    #[patch(key = KEY, parse = parse)]
    value: u8,
}

fn parse(_: &'static str, text: &str) -> Result<u8, u8> {
    text.parse().map_err(|_| 1)
}

fn main() {}

const KEY: &str = "VALUE";
