#[derive(Debug, ergonomics::Error)]
#[error("failed")]
struct Failure(#[source(optional)] std::io::Error);
fn main() {}
