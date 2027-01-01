#[derive(ergonomics::EnumCode)]
#[code(catalog)]
enum Mode {
    #[code("ready")]
    Ready,
}

impl Mode {
    const COUNT: usize = 1;
}
fn main() {}
