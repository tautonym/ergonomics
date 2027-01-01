#[ergonomics::extension(pub ValuesExt)]
impl Vec<String> {
    fn take_all(self) -> Self
    where
        Self: Sized,
    {
        self
    }
}

fn main() {
    let values = vec![String::from("owned")];
    let _ = values.take_all();
    drop(values);
}
