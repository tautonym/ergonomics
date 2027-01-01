mod hidden {
    #[derive(ergonomics::EnumCode)]
    enum Code {
        #[code("ready")]
        Ready,
    }
    pub fn value() -> Code {
        Code::Ready
    }
}
fn main() {
    let _ = hidden::value().as_str();
}
