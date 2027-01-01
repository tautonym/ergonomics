#[derive(ergonomics::Debug)]
struct Config {
    #[debug(omit(value))]
    token: String,
}
fn main() {}
