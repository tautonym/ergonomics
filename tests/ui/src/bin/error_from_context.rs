#[derive(Debug, ergonomics::Error)]
#[error("request {request}: {cause}")]
struct Failure {
    request: u64,
    #[from]
    cause: std::io::Error,
}
fn main() {}
