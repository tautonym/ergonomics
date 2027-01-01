mod component {
    pub struct Inner {
        value: u8,
    }
}

struct Owner {
    inner: component::Inner,
}

#[ergonomics::forward(fields = inner, copy)]
impl Owner {
    fn value(&self) -> u8;
}

fn main() {}
