#[ergonomics::extension(pub StringExt)]
impl String {
    unsafe fn observed(&self) -> usize {
        self.len()
    }
}

fn main() {}
