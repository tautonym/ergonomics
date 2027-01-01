#[ergonomics::extension(T)]
impl<T> Vec<T> {
    fn observed(&self) -> usize {
        self.len()
    }
}

fn main() {}
