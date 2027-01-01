#[ergonomics::extension(pub OwnedExt)]
impl String {
    async fn consumed(self) -> usize {
        std::future::pending::<()>().await;
        self.len()
    }
}

fn main() {
    let text = String::from("owned");
    let future = text.consumed();
    println!("{text}");
    drop(future);
}
