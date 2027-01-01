#[ergonomics::builder]
fn echo<'a>(value: &'a str) -> &str {
    value
}

fn main() {}
