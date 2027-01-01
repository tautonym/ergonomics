use ergonomics::Builder;

#[derive(Builder)]
struct Request {
    #[builder(required, into)]
    choice: Option<String>,
}

fn main() {}
