#[ergonomics::extension(pub StringExt)]
impl String {
    const MAXIMUM: usize = 8;
    fn observed(&self) -> usize {
        self.len()
    }
}

fn main() {}
