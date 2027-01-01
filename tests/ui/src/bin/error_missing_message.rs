#[derive(Debug, ergonomics::Error)]
enum Failure {
    #[error("ready")]
    Ready,
    Unnamed(std::io::Error),
}
fn main() {}
