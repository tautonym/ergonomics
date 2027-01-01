#[derive(ergonomics::Variants)]
enum Event {
    #[variant(is)]
    #[variant(as_ref)]
    Data(u8),
}

fn main() {}
