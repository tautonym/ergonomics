#[derive(Debug, ergonomics::Error)]
#[error("{0}")]
struct Failure(#[from(no_source)] String);
fn main() {
    let value = String::from("owned");
    let _ = Failure::from(value);
    println!("{value}");
}
