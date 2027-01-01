#[derive(ergonomics::With)]
struct Config {
    #[with]
    count: u8,
    #[cfg(any())]
    #[with]
    secret: u8,
}

fn main() {
    let _ = Config { count: 1 }.with_secret(3);
}
