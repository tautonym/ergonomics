struct Inner {
    value: u8,
}
struct Owner {
    inner: Inner,
}

#[ergonomics::forward(fields = inner, copy, borrow)]
impl Owner {
    fn value(&self) -> u8;
}

fn main() {}
