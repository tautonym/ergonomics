#[derive(ergonomics::Debug)]
struct Config {
    #[debug(summary = missing)]
    token: String,
}
fn summarize(_: &String) -> usize {
    1
}

fn main() {}
