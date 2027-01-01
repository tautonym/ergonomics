struct Inner<'a> {
    value: &'a mut u8,
}
struct Owner<'a> {
    inner: Inner<'a>,
}

#[ergonomics::forward(fields = inner, copy)]
impl<'a> Owner<'a> {
    fn value(&'a self) -> &'a u8;
}

fn main() {}
