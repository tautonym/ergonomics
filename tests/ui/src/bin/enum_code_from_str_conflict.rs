#[derive(ergonomics::EnumCode)]
#[code(display, from_str)]
enum Code {
    #[code("ready")]
    Ready,
}
impl core::str::FromStr for Code {
    type Err = ();
    fn from_str(_: &str) -> Result<Self, ()> {
        Ok(Self::Ready)
    }
}
fn main() {}
