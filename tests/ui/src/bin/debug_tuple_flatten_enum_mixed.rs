struct View {
    count: u8,
}
fn inspect(value: &u8) -> View {
    View { count: *value }
}
#[derive(ergonomics::Debug)]
enum Event {
    Named { value: u8 },
    Tuple(#[debug(summary = inspect, flatten(count))] u8, bool),
}
fn main() {}
