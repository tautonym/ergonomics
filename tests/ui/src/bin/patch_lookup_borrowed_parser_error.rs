#[derive(ergonomics::Patch)]
#[patch(lookup(error = &'a str))]
struct Config<'a> {
    retained: &'a str,
    #[patch(key = "VALUE", parse = parse)]
    value: u8,
}
fn parse<'a>(_: &'static str, text: &'a str) -> Result<u8, &'a str> {
    Err(text)
}
fn main() {}
