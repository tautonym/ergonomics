#[derive(Debug, ergonomics::Error)]
#[error("{0}")]
struct Failure(#[from(no_source)] String);
fn main() {
    let error = Failure::from(String::from("owned"));
    let _ = String::from(error);
}
