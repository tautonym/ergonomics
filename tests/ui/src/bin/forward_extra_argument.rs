struct Inner {
    value: u8,
}
struct Owner {
    inner: Inner,
}

#[ergonomics::forward(fields = inner, copy)]
impl Owner {
    fn value(&self, offset: u8) -> u8;
}

fn main() {}
