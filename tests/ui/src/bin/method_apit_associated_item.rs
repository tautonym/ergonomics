struct Service;
#[ergonomics::builder]
impl Service {
    #[builder]
    fn run(&self, values: impl Iterator<Item = u8>) -> usize {
        values.count()
    }
}
fn main() {
    let _ = Service.run_builder().values([1_u16].into_iter());
}
