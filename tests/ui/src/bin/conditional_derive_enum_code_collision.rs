#[derive(ergonomics::EnumCode)]
#[code(catalog)]
enum State {
    #[cfg(all())]
    #[code("same")]
    Ready,
    #[cfg(all())]
    #[code("same")]
    Busy,
}

fn main() {}
