struct Inner;
impl Inner {
    fn finish(self) {}
}
struct Handle {
    inner: Inner,
}
impl Drop for Handle {
    fn drop(&mut self) {}
}
#[ergonomics::delegate(to = inner)]
impl Handle {
    fn finish(self);
}

fn main() {}
