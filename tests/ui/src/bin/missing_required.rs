use ergonomics::Builder;

#[derive(Builder)]
struct Request {
    name: String,
    #[builder(default = 3)]
    attempts: u8,
}

fn main() {
    let _ = Request::builder().build();
}
