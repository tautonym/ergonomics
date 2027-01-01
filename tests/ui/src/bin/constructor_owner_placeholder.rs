struct Borrowed<'a>(&'a str);

#[ergonomics::builder]
impl Borrowed<'_> {
    #[builder]
    fn new(value: &'static str) -> Self {
        Self(value)
    }
}

fn main() {}
