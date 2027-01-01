struct Value;

#[ergonomics::builder]
impl Value {
    #[builder]
    fn builder() -> Self {
        Self
    }
}

fn main() {}
