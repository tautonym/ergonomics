#[derive(ergonomics::Debug)]
struct Config {
    #[debug(summary = summarize)]
    #[debug(summary = summarize)]
    token: String,
}
fn summarize(_: &String) -> usize {
    1
}

fn main() {}
