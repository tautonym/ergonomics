use ergonomics::Builder;

#[derive(Builder)]
struct Request {
    #[builder(required)]
    choice: Option<String>,
}

fn main() {
    let _ = Request::builder().build();
}
