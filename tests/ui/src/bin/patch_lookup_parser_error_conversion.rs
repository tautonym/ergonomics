struct ReadError;
struct ParseError;
impl From<ParseError> for ReadError {
    fn from(_: ParseError) -> Self {
        Self
    }
}
#[derive(ergonomics::Patch)]
#[patch(lookup(error = ReadError))]
struct Config {
    #[patch(key = "VALUE", parse = parse)]
    value: u8,
}
fn parse(_: &'static str, _: &str) -> Result<u8, ParseError> {
    Err(ParseError)
}
fn main() {}
