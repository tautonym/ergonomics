#[derive(ergonomics::Debug)]
struct Config {
    #[debug(summary = summarize)]
    token: String,
}
struct Opaque;
fn summarize(_: &String) -> Opaque {
    Opaque
}

fn main() {}
