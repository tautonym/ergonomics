struct Case;
#[ergonomics::builder]
impl Case {
    #[builder]
    fn new<#[cfg(all())] const N: usize>() -> Self {
        Self
    }
}
fn main() {}
