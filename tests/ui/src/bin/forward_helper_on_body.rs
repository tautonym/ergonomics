struct Inner {
    value: u8,
}
struct Owner {
    inner: Inner,
}

#[ergonomics::forward(fields = inner, copy)]
impl Owner {
    fn value(&self) -> u8;

    #[forward(field = value)]
    fn renamed(&self) -> u8 {
        self.inner.value
    }
}

fn main() {}
