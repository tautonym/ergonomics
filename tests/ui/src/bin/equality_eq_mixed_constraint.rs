use std::marker::PhantomData;
struct NoEquality;
#[derive(PartialEq, ergonomics::Eq)]
struct Key<Tag>(PhantomData<Tag>);
fn require_eq<T: Eq>() {}
fn main() {
    require_eq::<Key<NoEquality>>();
}
