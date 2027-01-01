struct Case;
#[ergonomics::builder]
impl Case {
    #[builder]
    fn new<'input, T>(value: &'input mut T) -> Self {
        let _ = value;
        Self
    }
}

fn main() {
    let mut value = 1;
    let pending = Case::builder().value(&mut value);
    let other = &mut value;
    let _ = pending.build();
    *other = 2;
}
