struct ReadError;
struct SourceError;
impl From<SourceError> for ReadError {
    fn from(_: SourceError) -> Self {
        Self
    }
}
#[derive(ergonomics::Patch)]
#[patch(lookup(error = ReadError))]
struct Config {
    #[patch(key = "VALUE", parse = parse)]
    value: u8,
}
fn parse(_: &'static str, _: &str) -> Result<u8, ReadError> {
    Ok(1)
}
fn main() {
    let _ = ConfigPatch::try_from_lookup(|_| Err::<Option<&str>, _>(SourceError));
}
