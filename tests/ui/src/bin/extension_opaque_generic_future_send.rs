use std::future::Future;

#[ergonomics::extension(pub JobExt)]
impl u8 {
    fn job(&self) -> impl Future<Output = u8> {
        std::future::ready(*self)
    }
}

fn require_send<F: Future + Send>(_future: F) {}
fn generic<T: JobExt + Send + Sync>(value: &T) {
    require_send(value.job());
}
fn main() {
    generic(&7_u8);
}
