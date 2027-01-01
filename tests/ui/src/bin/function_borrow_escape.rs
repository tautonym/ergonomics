#[ergonomics::builder]
fn echo<'a>(value: &'a str) -> &'a str {
    value
}

fn main() {
    let builder = {
        let text = String::from("local");
        echo_builder().value(&text)
    };
    let _ = builder.call();
}
