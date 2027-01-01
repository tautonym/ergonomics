struct Inner {
    value: u8,
}
struct Owner {
    inner: Inner,
}

#[ergonomics::forward(fields = inner, copy)]
impl Owner {
    #[cfg(all())]
    fn value(&self) -> u8;
}

fn main() {}
