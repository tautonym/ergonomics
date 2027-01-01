use core::marker::PhantomData;
struct NoTraits;
#[derive(PartialEq, ergonomics::PartialOrd)]
struct Key<Tag>(PhantomData<Tag>);
fn require_partial_order<T: PartialOrd>() {}
fn main() {
    require_partial_order::<Key<NoTraits>>();
}
