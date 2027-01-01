struct NoClone;

#[ergonomics::extension(pub ValuesExt)]
impl<T> Vec<T> {
    fn cloned_values(&self) -> Self
    where
        T: Clone,
        Self: Sized,
    {
        self.clone()
    }
}

fn main() {
    let _ = vec![NoClone].cloned_values();
}
