#[derive(Debug, ergonomics::Error)]
#[error("failed")]
struct Failure(
    #[source]
    #[source]
    std::io::Error,
);
fn main() {}
