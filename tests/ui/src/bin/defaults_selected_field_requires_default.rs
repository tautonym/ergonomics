struct Missing;
#[derive(ergonomics::Default)]
enum State {
    #[default]
    Ready(Missing),
    Closed,
}
fn main() {
    let _ = State::default();
}
