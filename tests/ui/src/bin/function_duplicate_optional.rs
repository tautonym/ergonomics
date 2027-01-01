#[ergonomics::builder]
fn describe(label: Option<String>) -> Option<String> {
    label
}

fn main() {
    let _ = describe_builder()
        .maybe_label(None)
        .label(String::from("late"))
        .call();
}
