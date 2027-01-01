struct CallbackError;
struct DeclaredError;
impl From<CallbackError> for DeclaredError {
    fn from(_: CallbackError) -> Self {
        Self
    }
}
#[derive(ergonomics::With)]
struct Config {
    #[with(validate_with_owner = check, error = DeclaredError)]
    value: u8,
}
fn check(_: &Config, _: &u8) -> Result<(), CallbackError> {
    Err(CallbackError)
}
fn main() {}
