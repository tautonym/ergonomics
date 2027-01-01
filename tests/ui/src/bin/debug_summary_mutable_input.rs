#[derive(ergonomics::Debug)]
struct Config {
    #[debug(summary = summarize)]
    token: String,
}
fn summarize(_: &mut String) -> u8 {
    1
}

fn main() {}
