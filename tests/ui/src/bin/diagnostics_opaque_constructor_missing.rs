struct Checked(usize);

#[ergonomics::builder]
impl<'a> Checked {
    #[builder]
    fn new(value: &'a str) -> Result<Self, impl std::fmt::Display> {
        if value.is_empty() {
            Err("empty value")
        } else {
            Ok(Self(value.len()))
        }
    }
}

fn main() {
    let _ = Checked::builder().build();
}
