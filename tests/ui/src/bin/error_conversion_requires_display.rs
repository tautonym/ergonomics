#[derive(Debug)]
struct NoDisplay;
#[derive(Debug, ergonomics::Error)]
#[error("{0}")]
struct Failure(#[from(no_source)] NoDisplay);
fn main() {}
