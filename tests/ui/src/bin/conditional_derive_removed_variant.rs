#[derive(ergonomics::EnumCode)]
#[code(catalog)]
enum State {
    #[code("ready")]
    Ready,
    #[cfg(any())]
    #[code("secret")]
    Secret,
}

fn main() {
    let _ = State::Secret;
}
