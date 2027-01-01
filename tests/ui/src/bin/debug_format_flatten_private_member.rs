mod inner {
    pub struct View {
        value: u8,
    }
    pub fn inspect(_: &u8) -> View {
        View { value: 0 }
    }
}
#[derive(ergonomics::Debug)]
struct Config {
    #[debug(summary = inner::inspect, flatten(value))]
    source: u8,
}
fn main() {}
