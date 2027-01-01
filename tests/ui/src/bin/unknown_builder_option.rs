use ergonomics::Builder;

#[derive(Builder)]
struct Request {
    #[builder(autofill)]
    count: usize,
}

fn main() {}
