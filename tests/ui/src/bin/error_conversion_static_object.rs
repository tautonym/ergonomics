#[derive(Debug, ergonomics::Error)]
#[error("{0}")]
struct Failure<'input>(#[from(no_source)] &'input str);
fn erase(input: &str) -> Box<dyn std::error::Error> {
    Box::new(Failure::from(input))
}
fn main() {}
