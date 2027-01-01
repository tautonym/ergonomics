#[derive(ergonomics::Debug)]
struct Config {
    #[debug(summary = |value: &String| value.len())]
    token: String,
}
fn summarize(_: &String) -> usize {
    1
}

fn main() {}
