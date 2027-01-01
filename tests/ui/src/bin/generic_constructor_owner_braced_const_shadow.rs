const COUNT: usize = 3;
struct Case<const N: usize>;
#[ergonomics::builder]
impl Case<{ COUNT }> {
    #[builder]
    fn new<const COUNT: usize>() -> Self {
        Self
    }
}
fn main() {}
