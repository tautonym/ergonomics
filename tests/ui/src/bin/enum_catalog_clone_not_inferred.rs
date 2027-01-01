#[derive(ergonomics::EnumCode)]
#[code(catalog)]
enum Mode {
    #[code("ready")]
    Ready,
}

fn require_clone<T: Clone>() {}
fn main() {
    require_clone::<Mode>();
}
