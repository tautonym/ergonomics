#[derive(ergonomics::Builder)]
struct Config {
    #[cfg(all())]
    #[builder(unknown_option)]
    selected: u8,
}

fn main() {}
