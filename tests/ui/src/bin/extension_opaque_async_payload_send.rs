use std::future::Future;

#[ergonomics::extension(pub PayloadExt)]
impl u8 {
    async fn values(&self) -> impl Iterator<Item = u8> + Send {
        std::future::ready(()).await;
        [*self].into_iter()
    }
}

fn require_send<F: Future + Send>(_future: F) {}
fn generic<T: PayloadExt + Send + Sync>(value: &T) {
    require_send(value.values());
}
fn main() {
    generic(&7_u8);
}
