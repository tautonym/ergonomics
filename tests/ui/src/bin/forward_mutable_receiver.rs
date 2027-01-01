struct Inner {
    value: u8,
}
struct Owner {
    inner: Inner,
}

#[ergonomics::forward(fields = inner, copy)]
impl Owner {
    fn value(&mut self) -> u8;
}

fn main() {}
