struct Borrowed<'a>(&'a str);

#[ergonomics::builder]
impl<'a> Borrowed<'a> {
    #[builder]
    fn new(value: &'a str) -> Result<Self, &str> {
        Ok(Self(value))
    }
}

fn main() {}
