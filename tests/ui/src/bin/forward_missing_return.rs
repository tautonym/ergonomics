struct Inner {
    value: (),
}
struct Owner {
    inner: Inner,
}

#[ergonomics::forward(fields = inner, copy)]
impl Owner {
    fn value(&self);
}

fn main() {}
