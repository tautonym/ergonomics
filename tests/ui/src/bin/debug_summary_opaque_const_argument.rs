#[derive(ergonomics::Debug)]
struct Config {
    #[debug(summary = summarize::<{ amount!() }>)]
    token: String,
}
macro_rules! amount {
    () => {
        1usize
    };
}
fn summarize<const N: usize>(_: &String) -> usize {
    N
}

fn main() {}
