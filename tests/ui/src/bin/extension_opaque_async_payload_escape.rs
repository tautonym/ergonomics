#[ergonomics::extension(pub SnapshotExt)]
impl u8 {
    async fn values(&self) -> impl Iterator<Item = u8> {
        std::future::ready(()).await;
        [*self].into_iter()
    }
}

async fn escaped() -> u8 {
    let values = {
        let number = 7_u8;
        number.values().await
    };
    values.sum()
}

fn main() {
    drop(escaped());
}
