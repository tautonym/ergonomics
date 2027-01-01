struct NoOrder;

#[ergonomics::extension(pub OrderedExt)]
impl<T: Ord> [T] {
    fn earliest(&self) -> Option<&T> {
        self.iter().min()
    }
}

fn main() {
    let values = [NoOrder];
    let _ = values.as_slice().earliest();
}
