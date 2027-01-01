use ergonomics::Builder;

#[derive(Builder)]
struct Request {
    label: Option<String>,
    maybe_label: bool,
}

fn main() {}
