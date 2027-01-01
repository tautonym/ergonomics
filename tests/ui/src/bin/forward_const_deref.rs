struct Inner {
    name: String,
}
struct Owner {
    inner: Inner,
}

#[ergonomics::forward(fields = inner, borrow)]
impl Owner {
    const fn name(&self) -> &str;
}

fn main() {}
