use ergonomics::Builder;

#[derive(Builder)]
#[repr(packed)]
struct Request {
    count: usize,
}

fn main() {}
