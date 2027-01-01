#[derive(Debug, ergonomics::Error)]
#[error("context {1}")]
struct Failure(#[from(no_source)] String, u8);
fn main() {}
