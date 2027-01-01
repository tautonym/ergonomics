struct Validated {
    key: String,
    body: Vec<u8>,
}

#[ergonomics::builder]
impl Validated {
    #[builder]
    fn new(key: String, body: Vec<u8>) -> Result<Self, &'static str> {
        if key.is_empty() {
            Err("empty key")
        } else {
            Ok(Self { key, body })
        }
    }
}

fn main() {
    let _ = Validated::builder().build();
}
