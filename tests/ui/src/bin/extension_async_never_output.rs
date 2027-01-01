#[ergonomics::extension(pub StopExt)]
impl u8 {
    async fn stopped(&self) -> ! {
        std::future::pending::<()>().await;
        panic!("stopped")
    }
}

fn main() {}
