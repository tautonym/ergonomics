#[derive(ergonomics::Patch)]
#[patch(lookup(error = ()))]
struct Config {
    #[patch(key = "VALUE", parse = parse)]
    value: u8,
}
fn parse(_: &'static str, text: &str) -> Result<u8, ()> {
    text.parse().map_err(|_| ())
}
fn main() {
    let _ = ConfigPatch::try_from_pair("VALUE", "3");
}
