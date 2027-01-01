#[derive(Debug, ergonomics::Error)]
enum Failure {
    #[error("first {0}")]
    First(#[from(no_source)] String),
    #[error("second {0}")]
    Second(#[from(no_source)] String),
}
fn main() {}
