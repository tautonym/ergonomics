#[derive(Debug, ergonomics::Error)]
enum Failure {
    #[error("first: {0}")]
    First(#[from] std::io::Error),
    #[error("second: {0}")]
    Second(#[from] std::io::Error),
}
fn main() {}
