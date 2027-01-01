#![allow(dead_code)]
struct Case;
#[ergonomics::builder]
impl Case {
    #[builder]
    fn new(action: impl FnOnce() -> usize + Send) -> Self {
        let _ = action();
        Self
    }
}
fn main() {
    let value = std::rc::Rc::new(1_u8);
    let _ = Case::builder().action(move || usize::from(*value)).build();
}
