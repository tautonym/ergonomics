struct Opaque;
struct View {
    value: Opaque,
}
fn inspect(_: &u8) -> View {
    View { value: Opaque }
}
#[derive(ergonomics::Debug)]
struct Config {
    #[debug(summary = inspect, flatten(value))]
    source: u8,
}
fn main() {}
