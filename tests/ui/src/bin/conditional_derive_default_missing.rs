#[derive(ergonomics::Default)]
enum State {
    Ready,
    #[cfg(any())]
    #[default]
    Removed,
}

fn main() {}
