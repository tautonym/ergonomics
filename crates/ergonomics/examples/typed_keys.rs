use std::collections::{HashMap, HashSet};
use std::marker::PhantomData;

// A schema marker needs none of the comparison or hashing traits.
struct Orders;

#[derive(
    ergonomics::Clone,
    ergonomics::Copy,
    ergonomics::PartialEq,
    ergonomics::Eq,
    ergonomics::Hash,
    ergonomics::Access,
)]
struct Id<Tag> {
    #[get(copy)]
    value: u64,
    tag: PhantomData<Tag>,
}

impl<Tag> Id<Tag> {
    fn new(value: u64) -> Self {
        Self {
            value,
            tag: PhantomData,
        }
    }
}

#[derive(Debug, ergonomics::Error)]
#[error("topic must not be empty")]
struct InvalidTopic;

#[derive(
    ergonomics::Clone,
    ergonomics::PartialEq,
    ergonomics::Eq,
    ergonomics::Hash,
    ergonomics::Value,
    ergonomics::Display,
)]
#[value(try_from = Self::new, from_str = Self::new, error = InvalidTopic, as_ref(deref))]
#[display(transparent)]
struct Topic(String);

impl Topic {
    fn new(value: impl Into<String>) -> Result<Self, InvalidTopic> {
        let input = value.into();
        let name = input.trim();
        if name.is_empty() {
            return Err(InvalidTopic);
        }
        Ok(Self(name.to_owned()))
    }
}

#[derive(ergonomics::Builder, ergonomics::Access)]
struct PublishRequest {
    #[get(copy)]
    id: Id<Orders>,
    #[get]
    topic: Topic,
    #[builder(default = 3)]
    #[get(copy)]
    attempts: u8,
}

fn main() -> Result<(), InvalidTopic> {
    let id = Id::<Orders>::new(42);
    let request = PublishRequest::builder()
        .id(id)
        .topic("  audit.events  ".parse()?)
        .build();

    let mut pending = HashMap::new();
    pending.insert(id, request);

    // An independently created typed ID finds the original request by value.
    let found = pending
        .get(&Id::<Orders>::new(42))
        .expect("the typed ID identifies the stored request");
    assert_eq!(found.id().value(), id.value());
    println!(
        "Request {}: {}, {} attempts",
        found.id().value(),
        found.topic(),
        found.attempts(),
    );

    let mut topics = HashSet::new();
    assert!(topics.insert(found.topic().clone()));
    assert!(!topics.insert("audit.events".parse()?));
    println!(
        "Pending requests: {}; unique normalized topics: {}",
        pending.len(),
        topics.len(),
    );

    match "   ".parse::<Topic>() {
        Err(error) => println!("Rejected by the constructor: {error}"),
        Ok(_) => panic!("a blank topic must be rejected"),
    }
    Ok(())
}
