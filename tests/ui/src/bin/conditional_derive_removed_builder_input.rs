#[derive(ergonomics::Builder)]
struct Config {
    #[builder(default = 1)]
    count: u8,
    #[cfg(any())]
    secret: u8,
}

fn main() {
    let _ = Config::builder().secret(3);
}
