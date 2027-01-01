#[derive(ergonomics::Patch)]
#[patch(lookup(error = u8))]
struct Config {
    #[patch(into, key = "VALUE", parse = parse)]
    value: String,
}
fn parse(_: &'static str, _: &str) -> Result<&'static str, u8> {
    Ok("value")
}
fn main() {}
