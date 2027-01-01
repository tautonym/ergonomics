#[derive(ergonomics::Patch)]
#[patch(lookup(error = u8))]
struct Config {
    #[patch(key = "VALUE", parse = parse::<{ #[allow(unused)] let count = 1; count }>)]
    value: u8,
}
fn parse<const N: usize>(_: &'static str, _: &str) -> Result<u8, u8> {
    Ok(N as u8)
}
fn main() {}
