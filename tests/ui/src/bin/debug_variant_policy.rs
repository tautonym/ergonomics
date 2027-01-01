#[derive(ergonomics::Debug)]
enum Event {
    #[debug(redact)]
    Token(String),
}
fn main() {}
