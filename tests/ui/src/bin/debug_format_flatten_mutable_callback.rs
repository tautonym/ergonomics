struct View {
    value: u8,
}
fn inspect(_: &mut u8) -> View {
    View { value: 0 }
}
#[derive(ergonomics::Debug)]
struct Config {
    #[debug(summary = inspect, flatten(value))]
    source: u8,
}
fn main() {}
