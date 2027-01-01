#[derive(Debug, ergonomics::Error)]
#[error("{label}")]
struct Borrowed<'a> {
    label: &'a str,
}
#[derive(Debug, ergonomics::Error)]
#[error("outer")]
struct Outer<'a> {
    #[source]
    cause: Borrowed<'a>,
}
fn main() {
    let message = String::from("local context");
    let error = Outer {
        cause: Borrowed {
            label: message.as_str(),
        },
    };
    let _ = std::error::Error::source(&error);
}
