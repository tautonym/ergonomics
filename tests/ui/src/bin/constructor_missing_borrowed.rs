struct Borrowed<'a, T>(&'a T);

#[ergonomics::builder]
impl<'a, T> Borrowed<'a, T> {
    #[builder]
    fn new(value: &'a T) -> Self {
        Self(value)
    }
}

fn main() {
    let _ = Borrowed::<u8>::builder().build();
}
