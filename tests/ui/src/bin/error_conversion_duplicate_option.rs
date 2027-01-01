#[derive(Debug, ergonomics::Error)]
#[error("value {0:?}")]
struct Failure(#[from(no_source, no_source)] u8);
fn main() {}
