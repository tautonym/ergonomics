#[derive(Debug, ergonomics::Error)]
#[error("failed")]
struct Failure(#[source] String);
fn main() {}
