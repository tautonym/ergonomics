#[derive(ergonomics::Debug)]
#[debug(explicit)]
struct Config {
    #[debug(summary = summarize)]
    token: String,
    missing: u8,
}
fn summarize(_: &String) -> usize {
    1
}

fn main() {}
