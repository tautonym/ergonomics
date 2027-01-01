#[ergonomics::extension(pub StringExt)]
impl String {
    pub fn observed(&self) -> usize {
        self.len()
    }
}

fn main() {}
