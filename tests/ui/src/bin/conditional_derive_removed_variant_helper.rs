#[derive(ergonomics::Variants)]
enum State {
    #[variant(is)]
    Ready,
    #[cfg(any())]
    #[variant(is)]
    Secret,
}

fn main() {
    let _ = State::Ready.is_secret();
}
