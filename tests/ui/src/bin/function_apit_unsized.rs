#[ergonomics::builder]
fn run(value: impl std::fmt::Display + ?Sized) -> String {
    value.to_string()
}
fn main() {}
