struct Inner;
impl Inner {
    fn value(&self) -> u8 {
        7
    }
}
struct Handle {
    inner: Inner,
}
trait Values {
    fn value(&self) -> u8;
}
#[ergonomics::delegate(to = inner)]
impl Values for Handle {
    fn value(&self) -> u8;
}
fn main() {}

#[test]
fn prior_trait_impl_rejection_now_forwards_the_selected_method() {
    main();
    assert_eq!(Values::value(&Handle { inner: Inner }), 7);
}
