struct Inner {
    value: String,
}
struct Owner {
    inner: Inner,
}

#[ergonomics::forward(fields = inner, copy)]
impl Owner {
    fn value(&self) -> String;
}

fn main() {}
