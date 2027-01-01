#![deny(warnings)]

use std::collections::HashMap;

mod records {
    use core::marker::PhantomData;

    // Schema tags do not need Clone, Eq, or Hash implementations.
    pub struct Orders;

    // This policy belongs to the module. Its only use is the Clone predicate.
    trait SnapshotSchema {}
    impl SnapshotSchema for Orders {}

    #[derive(
        ergonomics::Clone,
        ergonomics::PartialEq,
        ergonomics::Eq,
        ergonomics::Hash,
        ergonomics::Access,
    )]
    #[clone(bound(Schema: SnapshotSchema))]
    pub struct Key<Schema> {
        #[get(copy)]
        sequence: u64,
        schema: PhantomData<Schema>,
    }

    impl<Schema> Key<Schema> {
        pub fn new(sequence: u64) -> Self {
            Self {
                sequence,
                schema: PhantomData,
            }
        }
    }
}

fn main() {
    let order = records::Key::<records::Orders>::new(42);
    let receipt = order.clone();
    let labels = HashMap::from([(order, "ready to ship")]);

    assert_eq!(receipt.sequence(), 42);
    assert_eq!(labels.get(&receipt), Some(&"ready to ship"));
    println!("order {}: {}", receipt.sequence(), labels[&receipt]);
}
