#[derive(ergonomics::Debug)]
#[debug(explicit)]
struct Config {
    #[debug(skip)]
    token: String,
    missing: u8,
}
fn summarize(_: &String) -> usize {
    1
}

fn main() {}
