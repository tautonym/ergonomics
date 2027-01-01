#[derive(ergonomics::EnumCode)]
#[code(catalog)]
enum Mode {
    #[code("ready")]
    Ready,
}

fn require_copy<T: Copy>() {}
fn main() {
    require_copy::<Mode>();
}
