struct Inner {
    value: u8,
}
struct Owner {
    inner: Inner,
}

#[ergonomics::forward(fields = inner, borrow)]
impl Owner {
    fn value(self) -> &'static u8;
}

fn main() {}
