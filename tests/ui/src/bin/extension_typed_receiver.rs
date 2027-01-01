#[ergonomics::extension(pub StringExt)]
impl String {
    fn observed(self: Box<Self>) -> usize {
        self.len()
    }
}

fn main() {}
