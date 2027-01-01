struct Inner(String);
impl Inner {
    fn value(&self) -> &str {
        &self.0
    }
}
struct Handle {
    inner: Inner,
}
#[ergonomics::delegate(to = inner)]
impl Handle {
    fn value(&self) -> &'static str;
}

fn main() {}
