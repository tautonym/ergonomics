#[derive(ergonomics::Default)]
enum State {
    #[cfg(all())]
    #[default]
    Ready,
    #[cfg_attr(all(), default)]
    Busy,
}

fn main() {}
