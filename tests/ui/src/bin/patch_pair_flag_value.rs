#[derive(ergonomics::Patch)]
#[patch(lookup(error = (), pair = true))]
struct Config {
    #[patch(key = "VALUE", parse = parse)]
    value: u8,
}
fn parse(_: &'static str, text: &str) -> Result<u8, ()> {
    text.parse().map_err(|_| ())
}
fn main() {}
