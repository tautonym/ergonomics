#[derive(Debug, ergonomics::Error)]
#[error("two causes")]
struct Failure {
    #[source]
    first: std::io::Error,
    #[source]
    second: std::fmt::Error,
}
fn main() {}
