#[ergonomics::extension(pub StringExt)]
impl String {
    fn observed(&self, ref extra: usize) -> usize {
        self.len() + extra
    }
}

fn main() {}
