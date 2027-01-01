struct Inner {
    value: u8,
}
struct Owner {
    inner: Inner,
    retained: String,
}

#[ergonomics::forward(fields = inner, copy)]
impl Owner {
    fn value(self) -> u8;
}

fn main() {}
