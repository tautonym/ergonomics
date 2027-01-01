#[ergonomics::extension(pub StringExt)]
impl String {
    #[cfg(all())]
    fn observed(&self) -> usize {
        self.len()
    }
}

fn main() {}
