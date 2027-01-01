struct Service<T>(T);
#[ergonomics::builder]
impl<T> Service<T> {
    #[builder]
    fn run<T>(&self, value: T) -> T {
        value
    }
}
fn main() {}
