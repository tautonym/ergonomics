struct Service;
#[ergonomics::builder]
impl Service {
    #[builder]
    async fn run(&self, ready: impl std::future::Future<Output = ()>) {
        ready.await;
    }
}
fn main() {
    fn require_send<T: Send>(_: T) {}
    let service = Service;
    let value = std::rc::Rc::new(7);
    let future = service
        .run_builder()
        .ready(async move {
            drop(value);
        })
        .call();
    require_send(future);
}
