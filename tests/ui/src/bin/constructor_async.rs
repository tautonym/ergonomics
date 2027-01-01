struct Value;

#[ergonomics::builder]
impl Value {
    #[builder]
    async fn new() -> Self {
        Self
    }
}

fn main() {}
