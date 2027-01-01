struct Container<T> {
    value: T,
    label: Option<String>,
}

#[ergonomics::builder]
impl<T> Container<T> {
    #[builder]
    fn new(value: T, label: Option<String>) -> Self {
        Self { value, label }
    }
}

fn main() {
    let _ = Container::builder()
        .value(1)
        .maybe_label(None)
        .label(String::from("again"));
}
