#[ergonomics::extension(pub ArrayExt)]
impl<T, const N: usize> [T; N] {
    async fn first(&self) -> Option<&T> {
        std::future::ready(()).await;
        self.as_slice().first()
    }
}

fn main() {}
