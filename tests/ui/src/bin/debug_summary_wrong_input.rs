#[derive(ergonomics::Debug)]
struct Config {
    #[debug(summary = summarize)]
    token: String,
}
fn summarize(_: &u8) -> u8 {
    1
}

fn main() {}
