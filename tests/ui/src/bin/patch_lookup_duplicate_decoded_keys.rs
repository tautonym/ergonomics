#[derive(ergonomics::Patch)]
#[patch(lookup(error = u8))]
struct Config {
    #[patch(key = "VALUE", parse = parse)]
    first: u8,
    #[patch(key = "\u{56}ALUE", parse = parse)]
    second: u8,
}
fn parse(_: &'static str, text: &str) -> Result<u8, u8> {
    text.parse().map_err(|_| 1)
}
fn main() {}
