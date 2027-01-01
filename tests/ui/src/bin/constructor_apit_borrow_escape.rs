struct View<'a>(&'a str);
#[ergonomics::builder]
impl<'a> View<'a> {
    #[builder]
    fn new(value: impl Into<&'a str>) -> Self {
        Self(value.into())
    }
}
fn main() {
    let view = {
        let text = String::from("borrowed");
        View::builder().value(text.as_str()).build()
    };
    println!("{}", view.0);
}
