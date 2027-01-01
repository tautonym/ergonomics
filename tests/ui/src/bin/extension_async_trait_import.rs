mod helpers {
    #[ergonomics::extension(pub TextExt)]
    impl str {
        async fn observed(&self) -> usize {
            std::future::ready(()).await;
            self.len()
        }
    }
}

fn main() {
    drop("borrowed".observed());
}
