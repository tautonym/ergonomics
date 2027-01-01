use ergonomics::With;

#[derive(With)]
struct Options {
    #[with(const_fn, into)]
    label: String,
}

fn main() {}
