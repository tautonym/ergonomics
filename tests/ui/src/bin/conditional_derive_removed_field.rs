#[derive(ergonomics::Default)]
struct Config {
    value: u8,
    #[cfg(any())]
    removed: u8,
}

fn main() {
    let _ = Config {
        value: 1,
        removed: 2,
    };
}
