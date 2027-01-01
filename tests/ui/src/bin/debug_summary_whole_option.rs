#[derive(ergonomics::Debug)]
struct Config {
    #[debug(summary = summarize)]
    token: Option<String>,
}
fn summarize(_: &String) -> u8 {
    1
}

fn main() {}
