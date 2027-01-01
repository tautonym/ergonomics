struct Borrowed<'a, T: ?Sized>(&'a T);

#[ergonomics::builder]
impl<'a, T: ?Sized> Borrowed<'a, T> {
    #[builder]
    fn new(value: &'a T) -> Self {
        Self(value)
    }
}

fn main() {
    let pending;
    {
        let text = String::from("local");
        pending = Borrowed::builder().value(text.as_str());
    }
    let value = pending.build();
    println!("{}", value.0);
}
