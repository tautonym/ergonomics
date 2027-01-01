#[derive(ergonomics::Debug)]
struct Config {
    #[debug(summary = #[allow(unused)] summarize)]
    token: String,
}
fn summarize(_: &String) -> usize {
    1
}

fn main() {}
