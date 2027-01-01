struct View {
    value: u8,
}
fn inspect(value: &u8) -> View {
    View { value: *value }
}
#[derive(ergonomics::Debug)]
struct Config {
    #[debug(summary = inspect, flatten(value))]
    source: u8,
    #[debug(summary = inspect, flatten(value))]
    other: u8,
}
fn main() {}
