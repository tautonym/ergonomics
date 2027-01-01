trait Count {
    fn count(&self) -> usize;
}
fn summarize<T: Count>(value: &T) -> usize {
    value.count()
}
#[derive(ergonomics::Debug)]
struct Config<T> {
    #[debug(summary = summarize::<T>)]
    value: T,
}
fn main() {}
