use ergonomics::Builder;

#[derive(Builder)]
struct Request {
    #[builder(into)]
    label: Option<String>,
}

fn main() {
    let _ = Request::builder().maybe_label(Some("borrowed"));
}
