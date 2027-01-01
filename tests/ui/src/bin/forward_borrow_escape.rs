struct Inner {
    name: String,
}
struct Owner {
    inner: Inner,
}

#[ergonomics::forward(fields = inner, borrow)]
impl Owner {
    fn name(&self) -> &str;
}

fn leak() -> &'static str {
    let owner = Owner {
        inner: Inner {
            name: "temporary".into(),
        },
    };
    owner.name()
}

fn main() {
    let _ = leak();
}
