#[derive(ergonomics::FieldGroup)]
#[group(name = items, item = &str)]
struct Value {
    #[group(items)]
    value: String,
}

fn escape() -> [&'static str; 1] {
    let value = Value {
        value: String::from("local"),
    };
    value.items()
}

fn main() {
    let _ = escape();
}
