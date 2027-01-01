#[derive(Debug, ergonomics::Error)]
#[error(transparent)]
struct Failure(#[from(no_source)] std::io::Error);
fn main() {}
