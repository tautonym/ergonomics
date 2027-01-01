#[derive(ergonomics::Variants)]
enum Event {
    #[variant(is)]
    HTTPError(u8),
    #[variant(as_ref)]
    HttpError(u16),
}

fn main() {}
