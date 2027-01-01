struct View {
    count: u8,
}
fn inspect(value: &u8) -> View {
    View { count: *value }
}
#[derive(ergonomics::Debug)]
struct Registry(
    #[debug(summary = inspect, flatten(count))] u8,
    #[debug(summary = inspect, flatten(count))] u8,
);
fn main() {}
