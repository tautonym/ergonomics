use ergonomics::Builder;

#[derive(Builder)]
struct Request {
    name: String,
}

fn main() {
    let _ = Request::builder()
        .name(String::from("first"))
        .name(String::from("second"));
}
