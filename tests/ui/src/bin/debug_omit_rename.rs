#[derive(ergonomics::Debug)]
struct Config {
    #[debug(omit, rename = "secret")]
    token: String,
}
fn main() {}
