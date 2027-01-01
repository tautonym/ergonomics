#[derive(ergonomics::Debug)]
struct Config {
    #[debug(summary = summarize::<{ #[allow(unused)] let value = 1; value }>)]
    token: String,
}
fn summarize<const N: usize>(_: &String) -> usize {
    N
}

fn main() {}
