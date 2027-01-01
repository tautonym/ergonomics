struct Case;
#[ergonomics::builder]
impl Case {
    #[builder]
    fn new<#[cfg(all())] T>(value: T) -> Self {
        Self
    }
}
fn main() {}
