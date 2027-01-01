#[ergonomics::extension(pub StringExt)]
impl String {
    #[expect(dead_code)]
    fn observed(&self) -> usize {
        self.len()
    }
}

fn main() {}
