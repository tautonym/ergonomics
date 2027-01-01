#[ergonomics::extension(pub TextExt)]
impl str {
    async fn observed(&self) -> usize {
        std::future::ready(()).await;
        self.len()
    }
}

fn dynamic(_value: &dyn TextExt) {}

fn main() {}
