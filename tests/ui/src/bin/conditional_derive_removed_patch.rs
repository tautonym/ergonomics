#[derive(ergonomics::Patch)]
struct Config {
    #[patch]
    count: u8,
    #[cfg(any())]
    #[patch]
    secret: u8,
}

fn main() {
    let _ = ConfigPatch::new().secret(3);
}
