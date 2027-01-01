#[derive(ergonomics::Clone)]
enum Event {
    #[clone(bound())]
    Ready,
}

fn main() {}
