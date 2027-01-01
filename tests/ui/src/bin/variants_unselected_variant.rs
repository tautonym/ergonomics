#[derive(ergonomics::Variants)]
enum Event {
    #[variant(is)]
    Known,
    Hidden,
}

fn main() {
    let _ = Event::Hidden.is_hidden();
}
