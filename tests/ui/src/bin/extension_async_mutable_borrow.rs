#[ergonomics::extension(pub MutationExt)]
impl Vec<u8> {
    async fn changed(&mut self) {
        std::future::pending::<()>().await;
        self.push(2);
    }
}

fn main() {
    let mut bytes = vec![1];
    let future = bytes.changed();
    bytes.push(3);
    drop(future);
}
