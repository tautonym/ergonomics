macro_rules! problem {
    () => {
        u8
    };
}
#[derive(ergonomics::Patch)]
#[patch(lookup(error = problem!()))]
struct Config {
    #[patch(key = "VALUE", parse = parse)]
    value: u8,
}

fn parse(_: &'static str, text: &str) -> Result<u8, u8> {
    text.parse().map_err(|_| 1)
}

fn main() {}
