struct View {
    value: u8,
}
fn inspect(_: &u8) -> View {
    View { value: 0 }
}
#[derive(ergonomics::Debug)]
struct Config(#[debug(summary = inspect, flatten(value))] u8);
fn main() {}
