struct Mask<T, E>(core::result::Result<T, E>);
impl<T, E> core::ops::Deref for Mask<T, E> {
    type Target = core::result::Result<T, E>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl<T, E> core::ops::DerefMut for Mask<T, E> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}
type Reply<T> = Mask<T, ()>;
struct Value;
#[ergonomics::builder]
impl Value {
    #[builder]
    fn new() -> Reply<Self> {
        Mask(Ok(Self))
    }
}
fn main() {}
