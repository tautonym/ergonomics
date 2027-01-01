#[derive(Debug, ergonomics::Error)]
#[error("invalid")]
struct Failure<T: Copy>(#[from(no_source)] T);
fn main() {
    let _ = Failure::from(String::from("not Copy"));
}
