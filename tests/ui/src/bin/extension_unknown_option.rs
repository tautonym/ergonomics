#[ergonomics::extension(name = StringExt)]
impl String {
    fn observed(&self) -> usize {
        self.len()
    }
}

fn main() {}
