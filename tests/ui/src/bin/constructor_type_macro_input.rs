macro_rules! input {
    () => {
        u8
    };
}

struct Container;

#[ergonomics::builder]
impl Container {
    #[builder]
    fn new(value: input!()) -> Self {
        let _ = value;
        Self
    }
}

fn main() {}
