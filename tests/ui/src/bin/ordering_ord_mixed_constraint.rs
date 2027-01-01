use core::marker::PhantomData;
struct NoTraits;
#[derive(ergonomics::PartialEq, ergonomics::Eq, PartialOrd, ergonomics::Ord)]
struct Key<Tag>(PhantomData<Tag>);
fn require_order<T: Ord>() {}
fn main() {
    require_order::<Key<NoTraits>>();
}
