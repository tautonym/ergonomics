use ergonomics::Builder;

#[derive(Builder)]
struct Request {
    #[builder(into, into)]
    name: String,
}

fn main() {}
