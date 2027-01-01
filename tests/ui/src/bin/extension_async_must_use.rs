#![deny(unused_must_use)]

#[ergonomics::extension(pub TextExt)]
impl str {
    #[must_use = "await the extension operation"]
    async fn observed(&self) -> usize {
        std::future::ready(()).await;
        self.len()
    }
}

fn main() {
    "borrowed".observed();
}
