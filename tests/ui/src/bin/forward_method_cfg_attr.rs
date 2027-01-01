struct Inner {
    value: u8,
}
struct Owner {
    inner: Inner,
}

#[ergonomics::forward(fields = inner, copy)]
impl Owner {
    #[cfg_attr(all(), doc = "conditional documentation")]
    fn value(&self) -> u8;
}

fn main() {}
