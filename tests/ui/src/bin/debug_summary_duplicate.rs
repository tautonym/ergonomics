#[derive(ergonomics::Debug)]
struct Config {
    #[debug(summary = summarize, summary = summarize)]
    token: String,
}
fn summarize(_: &String) -> usize {
    1
}

fn main() {}
