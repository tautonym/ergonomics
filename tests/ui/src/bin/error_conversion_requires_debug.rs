#[derive(ergonomics::Error)]
#[error("invalid")]
struct Failure(#[from(no_source)] String);
fn main() {}
