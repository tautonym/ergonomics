const MARKER: &str = "[redacted]";
#[derive(ergonomics::Debug)]
struct Config {
    #[debug(redact = MARKER)]
    token: String,
}
fn main() {}
