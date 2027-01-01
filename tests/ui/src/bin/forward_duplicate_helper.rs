struct Inner {
    value: u8,
}
struct Owner {
    inner: Inner,
}

#[ergonomics::forward(fields = inner, copy)]
impl Owner {
    #[forward(field = value)]
    #[forward(field = value)]
    fn renamed(&self) -> u8;
}

fn main() {}
