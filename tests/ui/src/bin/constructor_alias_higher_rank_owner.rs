struct Owner<T>(T);
type Reply = core::result::Result<Owner<for<'a> fn(&'a str)>, ()>;
#[ergonomics::builder]
impl Owner<fn(&'static str)> {
    #[builder]
    fn new() -> Reply {
        Ok(Owner(|_| {}))
    }
}
fn main() {}
