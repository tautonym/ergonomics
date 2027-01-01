#[ergonomics::extension(pub TextExt)]
impl str {
    fn view(&self) -> &str {
        self
    }
}

fn escape() -> &'static str {
    let value = String::from("temporary");
    value.as_str().view()
}

fn main() {
    let _ = escape();
}
