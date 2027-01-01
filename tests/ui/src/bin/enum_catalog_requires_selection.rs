#[derive(ergonomics::EnumCode)]
enum Mode {
    #[code("ready")]
    Ready,
}
fn main() {
    let _ = Mode::COUNT;
}
