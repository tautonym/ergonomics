#[derive(ergonomics::Debug)]
struct Config {
    #[cfg(all())]
    #[debug(rename = "value")]
    enabled: u8,
    value: u8,
}
fn main() {}
