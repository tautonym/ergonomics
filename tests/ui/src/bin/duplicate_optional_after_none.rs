use ergonomics::Builder;

#[derive(Builder)]
struct Request {
    label: Option<String>,
}

fn main() {
    let _ = Request::builder()
        .maybe_label(None)
        .label(String::from("second"));
}
