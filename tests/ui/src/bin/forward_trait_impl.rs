trait Value {
    fn value(&self) -> u8;
}
struct Inner {
    value: u8,
}
struct Owner {
    inner: Inner,
}

#[ergonomics::forward(fields = inner, copy)]
impl Value for Owner {
    fn value(&self) -> u8;
}

fn main() {}
