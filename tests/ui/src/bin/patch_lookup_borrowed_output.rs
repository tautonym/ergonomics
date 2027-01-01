#[derive(ergonomics::Patch)]
#[patch(lookup(error = u8))]
struct Config<'a> {
    #[patch(key = "VALUE", parse = parse)]
    value: &'a str,
}
fn parse<'a>(_: &'static str, text: &'a str) -> Result<&'a str, u8> {
    Ok(text)
}
fn main() {}
