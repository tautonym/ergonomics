#[derive(ergonomics::Debug)]
struct Config {
    #[debug(omit, skip)]
    token: String,
}
fn main() {}
