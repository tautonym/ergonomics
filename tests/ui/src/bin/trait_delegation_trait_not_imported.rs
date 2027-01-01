mod component {
    pub struct Inner;
    pub trait Native {
        fn value(&self) -> u8;
    }
    impl Native for Inner {
        fn value(&self) -> u8 {
            1
        }
    }
}
struct Handle(component::Inner);
trait Read {
    fn value(&self) -> u8;
}
#[ergonomics::delegate(to = 0)]
impl Read for Handle {
    fn value(&self) -> u8;
}
fn main() {}
