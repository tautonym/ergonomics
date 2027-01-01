struct Cause;
struct PublicError;
impl From<Cause> for PublicError {
    fn from(_: Cause) -> Self {
        Self
    }
}
#[derive(ergonomics::With)]
struct Config {
    #[with(validate = check, error = PublicError)]
    value: u8,
}
fn check(_: &u8) -> Result<(), Cause> {
    Err(Cause)
}
fn main() {}
