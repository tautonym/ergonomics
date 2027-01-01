#[ergonomics::extension(pub TextExt)]
impl str {
    #[track_caller]
    async fn observed(&self) -> usize {
        self.len()
    }
}

fn main() {}
