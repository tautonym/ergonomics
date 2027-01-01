#[ergonomics::extension(pub TextExt)]
impl str {
    async fn viewed(&self) -> &str {
        std::future::ready(()).await;
        self
    }
}

async fn escaped() -> &'static str {
    let text = String::from("borrowed");
    text.as_str().viewed().await
}

fn main() {
    drop(escaped());
}
