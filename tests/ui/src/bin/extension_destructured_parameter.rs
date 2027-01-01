#[ergonomics::extension(pub StringExt)]
impl String {
    fn observed(&self, (left, right): (usize, usize)) -> usize {
        self.len() + left + right
    }
}

fn main() {}
