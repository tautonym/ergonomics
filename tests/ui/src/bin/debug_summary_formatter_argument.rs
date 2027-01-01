#[derive(ergonomics::Debug)]
struct Config {
    #[debug(summary = summarize)]
    token: String,
}
fn summarize(_: &String, _: &mut core::fmt::Formatter<'_>) -> u8 {
    1
}

fn main() {}
