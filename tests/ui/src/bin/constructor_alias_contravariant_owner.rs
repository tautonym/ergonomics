struct Owner<'a>(core::marker::PhantomData<fn(&'a str)>);
type Reply = core::result::Result<Owner<'static>, ()>;
#[ergonomics::builder]
impl<'a> Owner<'a> {
    #[builder]
    fn new() -> Reply {
        Ok(Owner(core::marker::PhantomData))
    }
}
fn main() {}
