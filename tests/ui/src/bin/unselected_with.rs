use ergonomics::With;

#[derive(With)]
struct Options {
    #[with]
    selected: bool,
    hidden: bool,
}

fn main() {
    let _ = Options {
        selected: false,
        hidden: false,
    }
    .with_hidden(true);
}
