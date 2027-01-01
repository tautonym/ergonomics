#[derive(ergonomics::Debug)]
struct Config {
    #[debug(omit, flatten(count))]
    token: String,
}
fn main() {}
