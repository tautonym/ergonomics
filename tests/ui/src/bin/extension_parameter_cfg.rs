#[ergonomics::extension(pub StringExt)]
impl String {
    fn observed(&self, #[cfg(all())] extra: usize) -> usize {
        self.len() + extra
    }
}

fn main() {}
