#[ergonomics::extension(pub CopyExt)]
impl u8 {
    async fn copied(&self) -> Option<impl Copy + use<>> {
        std::future::ready(()).await;
        Some(*self)
    }
}

fn main() {}
