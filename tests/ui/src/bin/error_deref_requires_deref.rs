#[derive(Debug, ergonomics::Error)]
#[error("failed")]
struct Failure(#[source(deref)] u16);
fn main() {}
