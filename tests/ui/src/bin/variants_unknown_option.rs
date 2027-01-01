#[derive(ergonomics::Variants)]
enum Event {
    #[variant(is, into)]
    Data(u8),
}

fn main() {}
