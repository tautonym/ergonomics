#[ergonomics::extension(pub StringExt)]
impl String {
    fn observed(&self, value: _) -> usize {
        self.len() + value
    }
}

fn main() {}
