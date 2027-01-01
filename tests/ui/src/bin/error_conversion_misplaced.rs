#[derive(Debug, ergonomics::Error)]
#[error("invalid")]
#[from(no_source)]
struct Failure(u8);
fn main() {}
