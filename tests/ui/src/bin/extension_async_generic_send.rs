use std::future::Future;

#[ergonomics::extension(pub SnapshotExt)]
impl u8 {
    async fn snapshot(&self) -> u8 {
        std::future::ready(()).await;
        *self
    }
}

fn require_send<F: Future + Send>(_future: F) {}

fn generic<T: SnapshotExt + Send + Sync>(value: &T) {
    require_send(value.snapshot());
}

fn main() {
    generic(&7_u8);
}
