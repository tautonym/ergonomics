#[derive(ergonomics::Debug)]
struct Config {
    #[cfg_attr(all(), debug(show, redact))]
    selected: u8,
}

fn main() {}
