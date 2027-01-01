#[derive(ergonomics::Variants)]
enum Event {
    #[variant(as_ref)]
    Data(#[variant(is)] u8),
}

fn main() {}
