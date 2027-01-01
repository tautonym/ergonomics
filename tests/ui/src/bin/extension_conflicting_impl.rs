#[ergonomics::extension(pub StringExt)]
impl String {
    fn observed(&self) -> usize {
        self.len()
    }
}

impl StringExt for String {
    fn observed(&self) -> usize {
        0
    }
}

fn main() {}
