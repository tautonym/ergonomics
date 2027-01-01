#[derive(Debug, ergonomics::Error)]
#[error("{0}")]
struct Failure(#[from(no_source)] String);
fn main() {
    let _ = Failure::from("borrowed");
}
