struct Case<const N: usize>;
#[ergonomics::builder]
impl<const N: usize> Case<N> {
    #[builder]
    fn new<const N: usize>() -> Self {
        Self
    }
}
fn main() {}
