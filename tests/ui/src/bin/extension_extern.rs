#[ergonomics::extension(pub StringExt)]
impl String {
    extern "C" fn observed(&self) -> usize {
        self.len()
    }
}

fn main() {}
