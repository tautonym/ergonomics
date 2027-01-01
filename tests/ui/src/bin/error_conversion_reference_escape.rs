use ergonomics_reference::error_boundary::{submit, RequestError};
fn invalid() -> RequestError<'static> {
    let text = String::from("not-a-count");
    submit("events", text.as_str(), |_| Ok(())).unwrap_err()
}
fn main() {}
