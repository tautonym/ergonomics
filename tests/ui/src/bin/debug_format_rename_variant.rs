#[derive(ergonomics::Debug)]
enum Config {
    #[debug(rename = "Ready")]
    Value(u8),
}
fn main() {}
