#![allow(dead_code)]
struct Case;
#[ergonomics::builder]
impl Case {
    #[builder]
    fn new(mut action: impl FnMut()) -> Self {
        action();
        Self
    }
}
fn main() {
    let mut count = 0;
    let builder = Case::builder().action(|| {
        count += 1;
    });
    println!("{count}");
    let _ = builder.build();
}
