#[derive(ergonomics::EnumCode)]
#[code(catalog)]
enum Mode {
    #[code("ready")]
    Ready,
}

fn main() {
    let _: Mode = core::convert::From::from(0usize);
}
