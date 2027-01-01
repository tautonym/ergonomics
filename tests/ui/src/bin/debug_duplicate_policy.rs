#[derive(ergonomics::Debug)]
struct Config {
    #[debug(show)]
    #[debug(redact)]
    token: String,
}
fn main() {}
