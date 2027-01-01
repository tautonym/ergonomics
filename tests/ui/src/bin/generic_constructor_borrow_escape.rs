struct Case<'owner>(&'owner str);
#[ergonomics::builder]
impl<'owner> Case<'owner> {
    #[builder]
    fn new<'input>(value: &'input str) -> Self
    where
        'input: 'owner,
    {
        Self(value)
    }
}

fn escaped() -> Case<'static> {
    let text = String::from("temporary");
    Case::builder().value(text.as_str()).build()
}
fn main() {
    let _ = escaped();
}
