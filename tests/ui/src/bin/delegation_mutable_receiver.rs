struct Inner;
impl Inner {
    fn update(&mut self) {}
}
struct Handle {
    inner: Inner,
}
#[ergonomics::delegate(to = inner)]
impl Handle {
    fn update(&self);
}

fn main() {}
