#[derive(ergonomics::Debug)]
struct Config {
    #[debug(summary = summarize)]
    token: String,
}
async fn summarize(_: &String) -> u8 {
    1
}

fn main() {}
