#[ergonomics::extension(pub ValuesExt)]
impl<T = u8> Vec<T> {
    fn observed(&self) -> usize {
        self.len()
    }
}

fn main() {}
