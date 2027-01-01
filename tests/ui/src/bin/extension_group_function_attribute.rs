#[ergonomics::extension(pub StringExt)]
#[deprecated(note = "old group")]
impl String {
    fn observed(&self) -> usize {
        self.len()
    }
}

fn main() {}
