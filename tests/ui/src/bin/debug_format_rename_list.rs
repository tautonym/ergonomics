#[derive(ergonomics::Debug)]

struct Config {
    #[debug(rename("label"))]
    value: u8,
}
fn main() {}
