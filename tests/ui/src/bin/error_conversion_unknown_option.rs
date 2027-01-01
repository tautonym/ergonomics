#[derive(Debug, ergonomics::Error)]
#[error("value {0:?}")]
struct Failure(#[from(no_source, unexpected)] u8);
fn main() {}
