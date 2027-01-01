use ergonomics::With;

#[derive(With)]
struct Options {
    #[with(name = replace)]
    first: u8,
    #[with(name = replace)]
    second: u8,
}

fn main() {}
