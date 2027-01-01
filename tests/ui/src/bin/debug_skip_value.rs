#[derive(ergonomics::Debug)]
struct Config {
    #[debug(skip = true)]
    token: String,
}
fn summarize(_: &String) -> usize {
    1
}

fn main() {}
