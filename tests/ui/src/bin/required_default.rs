use ergonomics::Builder;

#[derive(Builder)]
struct Request {
    #[builder(required, default)]
    count: usize,
}

fn main() {}
