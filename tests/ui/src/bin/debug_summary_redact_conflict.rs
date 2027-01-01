#[derive(ergonomics::Debug)]
struct Config {
    #[debug(summary = summarize, redact)]
    token: String,
}
fn summarize(_: &String) -> usize {
    1
}

fn main() {}
