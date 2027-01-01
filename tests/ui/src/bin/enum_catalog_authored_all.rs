#[derive(ergonomics::EnumCode)]
#[code(catalog)]
enum Mode {
    #[code("ready")]
    Ready,
}

impl Mode {
    const ALL: [Self; 1] = [Self::Ready];
}
fn main() {}
