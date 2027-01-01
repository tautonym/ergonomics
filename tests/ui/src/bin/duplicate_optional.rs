use ergonomics::Builder;

#[derive(Builder)]
struct Request {
    label: Option<String>,
}

fn main() {
    let _ = Request::builder()
        .label(String::from("first"))
        .maybe_label(None);
}
