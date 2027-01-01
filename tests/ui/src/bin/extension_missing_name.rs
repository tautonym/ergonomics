#[ergonomics::extension]
impl String {
    fn observed(&self) -> usize {
        self.len()
    }
}

fn main() {}
