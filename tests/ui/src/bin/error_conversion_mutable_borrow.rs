#[derive(Debug, ergonomics::Error)]
#[error("{0}")]
struct Failure<'input>(#[from(no_source)] &'input str);
fn main() {
    let mut value = String::from("borrowed");
    let error = Failure::from(value.as_str());
    value.clear();
    println!("{error}");
}
