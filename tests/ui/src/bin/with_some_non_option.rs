use ergonomics::With;

#[derive(With)]
struct Options {
    #[with(some)]
    count: usize,
}

fn main() {}
