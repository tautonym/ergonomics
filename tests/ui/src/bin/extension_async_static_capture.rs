use std::future::Future;

#[ergonomics::extension(pub CaptureExt)]
impl u8 {
    async fn captured(&self, _unused: &str) -> u8 {
        std::future::pending::<()>().await;
        *self
    }
}

fn require_static<F: Future + 'static>(_future: F) {}

fn main() {
    static OWNER: u8 = 7;
    let label = String::from("still captured");
    require_static(OWNER.captured(&label));
}
