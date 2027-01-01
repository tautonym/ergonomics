#[derive(ergonomics::Default)]
enum State {
    #[default]
    Ready,
    Payload(#[default(7)] u8),
}
fn main() {}
