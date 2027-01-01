#[derive(Debug, ergonomics::Error)]
#[error("context {context}")]
struct Failure {
    #[from(no_source)]
    input: String,
    context: u8,
}
fn main() {}
