#[ergonomics::extension(pub StringExt)]
impl String {
    #[unknown]
    fn observed(&self) -> usize {
        self.len()
    }
}

fn main() {}
