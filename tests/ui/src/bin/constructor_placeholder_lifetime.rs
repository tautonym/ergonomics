use std::borrow::Cow;

struct Container;

#[ergonomics::builder]
impl Container {
    #[builder]
    fn new(value: Cow<'_, str>) -> Self {
        let _ = value;
        Self
    }
}

fn main() {}
