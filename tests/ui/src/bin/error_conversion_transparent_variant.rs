#[derive(Debug, ergonomics::Error)]
enum Failure {
    #[error(transparent)]
    Io(#[from(no_source)] std::io::Error),
}
fn main() {}
