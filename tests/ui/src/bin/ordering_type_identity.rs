use core::marker::PhantomData;
struct Orders;
struct Workers;
#[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::PartialOrd, ergonomics::Ord)]
struct Id<Tag> {
    value: u64,
    tag: PhantomData<Tag>,
}
fn main() {
    let order = Id::<Orders> {
        value: 1,
        tag: PhantomData,
    };
    let worker = Id::<Workers> {
        value: 1,
        tag: PhantomData,
    };
    let _ = order < worker;
}
