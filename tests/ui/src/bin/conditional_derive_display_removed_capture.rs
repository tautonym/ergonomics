#[derive(ergonomics::Display)]
#[display("{removed}")]
struct Config {
    value: u8,
    #[cfg(any())]
    removed: u8,
}

fn main() {}
