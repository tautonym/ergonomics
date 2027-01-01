#[derive(ergonomics::EnumCode)]
#[code(catalog)]
enum Mode {
    #[code("ready")]
    Ready,
}

impl Mode {
    fn index(&self) -> usize {
        0
    }
}
fn main() {}
