#[derive(Debug, ergonomics::Error)]
#[error("failed")]
struct Failure(#[from(into)] std::io::Error);
fn main() {}
