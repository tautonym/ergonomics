#[derive(ergonomics::EnumCode)]
#[code(catalog)]
enum Mode {
    #[code("ready")]
    Ready,
}

impl Mode {
    fn from_index(_: usize) -> Option<Self> {
        Some(Self::Ready)
    }
}
fn main() {}
