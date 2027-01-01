#[derive(ergonomics::Debug)]
struct Config {
    #[debug(summary = 7)]
    token: String,
}
fn summarize(_: &String) -> usize {
    1
}

fn main() {}
