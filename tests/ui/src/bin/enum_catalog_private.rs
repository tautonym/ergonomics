mod hidden {
    #[derive(ergonomics::EnumCode)]
    #[code(catalog)]
    enum Mode {
        #[code("ready")]
        Ready,
    }
}
fn main() {
    let _ = hidden::Mode::ALL;
}
