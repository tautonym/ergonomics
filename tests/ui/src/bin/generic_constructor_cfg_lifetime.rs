struct Case;
#[ergonomics::builder]
impl Case {
    #[builder]
    fn new<#[cfg_attr(all(), allow(unused))] 'a>(value: &'a str) -> Self {
        Self
    }
}
fn main() {}
