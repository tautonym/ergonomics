#[derive(ergonomics::Debug)]
struct Config {
    #[debug(summary = summarize)]
    token: String,
}
fn summarize() -> u8 {
    1
}

fn main() {}
