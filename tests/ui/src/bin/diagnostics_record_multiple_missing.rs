#[derive(ergonomics::Builder)]
struct Upload {
    key: String,
    body: Vec<u8>,
    #[builder(default = 3)]
    attempts: u8,
}

fn main() {
    let _ = Upload::builder().build();
}
