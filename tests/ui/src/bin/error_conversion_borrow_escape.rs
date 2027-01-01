#[derive(Debug, ergonomics::Error)]
#[error("{0}")]
struct Failure<'input>(#[from(no_source)] &'input str);
fn main() {
    let error;
    {
        let input = String::from("local");
        error = Failure::from(input.as_str());
    }
    println!("{error}");
}
