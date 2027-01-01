#[derive(ergonomics::Debug)]
struct Config {
    #[debug(show, redact)]
    token: String,
}
fn main() {}
