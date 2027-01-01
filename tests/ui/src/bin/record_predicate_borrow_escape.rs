#[derive(ergonomics::Validate)]
#[validate(error = &'_ str)]
struct Record {
    #[validate(predicate = |value| !value.is_empty(), error = self.value.as_str())]
    value: String,
}

fn escape() -> &'static str {
    Record {
        value: String::new(),
    }
    .validate()
    .unwrap_err()
}

fn main() {
    let _ = escape();
}
