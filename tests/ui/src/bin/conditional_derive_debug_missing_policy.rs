#[derive(ergonomics::Debug)]
#[debug(explicit)]
struct Config {
    #[cfg(all())]
    selected: u8,
    #[cfg(any())]
    #[debug(redact)]
    removed: u8,
}

fn main() {}
