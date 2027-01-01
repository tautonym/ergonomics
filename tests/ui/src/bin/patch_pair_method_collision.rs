#[derive(ergonomics::Patch)]
#[patch(lookup(error = (), pair))]
struct Config {
    #[patch(key = "VALUE", parse = parse)]
    try_from_pair: u8,
}
fn parse(_: &'static str, text: &str) -> Result<u8, ()> {
    text.parse().map_err(|_| ())
}
fn main() {}
