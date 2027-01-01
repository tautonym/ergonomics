struct Case;
#[ergonomics::builder]
impl Case {
    #[builder]
    fn new<T>(value: T) -> Self {
        let _ = value;
        Self
    }
}

fn main() {
    let pending = Case::builder().value(String::from("once"));
    let _ = pending.build();
    let _ = pending.build();
}
