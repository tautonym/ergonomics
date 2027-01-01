struct Inner;
impl Inner {
    fn duplicate(&self) -> Self {
        Self
    }
}
struct Handle {
    inner: Inner,
}
#[ergonomics::delegate(to = inner)]
impl Handle {
    fn duplicate(&self) -> Self;
}

fn main() {}
