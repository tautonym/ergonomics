#[derive(ergonomics::Patch)]
#[patch(lookup(error = u8))]
struct Config {
    #[patch(key = "VALUE", parse = parse)]
    value: u8,
}

fn parse(_: &'static str, text: &str) -> Result<u8, u8> {
    text.parse().map_err(|_| 1)
}

fn main() {
    let _ = ConfigPatch::try_from_lookup(|_| Ok(Some(7u8)));
}
