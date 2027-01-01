#![deny(deprecated)]

#[ergonomics::extension(pub TextExt)]
impl str {
    #[deprecated(note = "use the replacement async view")]
    async fn legacy(&self) -> &str {
        std::future::ready(()).await;
        self
    }
}

fn main() {
    drop("legacy".legacy());
}
