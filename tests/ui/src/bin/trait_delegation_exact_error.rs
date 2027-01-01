struct InnerError;
struct DeclaredError;
impl From<InnerError> for DeclaredError {
    fn from(_: InnerError) -> Self {
        Self
    }
}
struct Inner;
impl Inner {
    fn value(&self) -> Result<(), InnerError> {
        Err(InnerError)
    }
}
struct Handle(Inner);
trait Read {
    type Error;
    fn value(&self) -> Result<(), Self::Error>;
}
#[ergonomics::delegate(to = 0)]
impl Read for Handle {
    type Error = DeclaredError;
    fn value(&self) -> Result<(), Self::Error>;
}
fn main() {}
