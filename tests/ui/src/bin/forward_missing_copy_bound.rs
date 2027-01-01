struct Inner<T> {
    value: T,
}
struct Owner<T> {
    inner: Inner<T>,
}

#[ergonomics::forward(fields = inner, copy)]
impl<T> Owner<T> {
    fn value(&self) -> T;
}

fn main() {}
