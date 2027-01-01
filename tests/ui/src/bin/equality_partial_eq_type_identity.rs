use std::marker::PhantomData;
struct Orders;
struct Workers;
#[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::Hash)]
struct Id<Tag> {
    value: u64,
    tag: PhantomData<Tag>,
}
fn main() {
    let order = Id::<Orders> {
        value: 7,
        tag: PhantomData,
    };
    let worker = Id::<Workers> {
        value: 7,
        tag: PhantomData,
    };
    let _ = order == worker;
}
