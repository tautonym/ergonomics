#[derive(ergonomics::EnumCode)]
#[code(catalog)]
enum Mode {
    #[code("ready")]
    Ready,
}

impl Drop for Mode {
    fn drop(&mut self) {}
}
const INDEX: usize = Mode::Ready.index();
fn main() {
    let _ = INDEX;
}
