#[derive(ergonomics::Debug)]
struct Config {
    #[debug(skip, show)]
    token: String,
}
fn summarize(_: &String) -> usize {
    1
}

fn main() {}
