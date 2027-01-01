#[derive(Debug, ergonomics::Error)]
#[error("value {0:?}")]
struct Failure(#[from()] u8);
fn main() {}
