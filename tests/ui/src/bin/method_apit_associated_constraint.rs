struct Service;
#[ergonomics::builder]
impl Service {
    #[builder]
    fn run(&self, values: impl Iterator<Item: std::fmt::Display>) -> usize {
        values.count()
    }
}
fn main() {
    struct Hidden;
    let _ = Service.run_builder().values([Hidden].into_iter());
}
