#[derive(ergonomics::Patch)]
#[patch(lookup(error = (), pair))]
struct Config {
    #[patch(key = "VALUE", parse = parse)]
    value: u8,
}
fn parse(_: &'static str, text: &str) -> Result<u8, ()> {
    text.parse().map_err(|_| ())
}
fn main() {
    let value = String::from("3");
    let _ = ConfigPatch::try_from_pair("VALUE", value);
    drop(value);
}
