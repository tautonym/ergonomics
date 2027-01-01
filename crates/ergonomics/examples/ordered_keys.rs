use std::collections::BTreeMap;
use std::marker::PhantomData;

// A stream marker identifies the kind of offset. It needs no ordering traits.
struct Audit;

#[derive(
    ergonomics::Clone,
    ergonomics::Copy,
    ergonomics::PartialEq,
    ergonomics::Eq,
    ergonomics::PartialOrd,
    ergonomics::Ord,
    ergonomics::Access,
)]
struct Offset<Stream> {
    #[get(copy)]
    value: u64,
    stream: PhantomData<Stream>,
}

impl<Stream> Offset<Stream> {
    fn new(value: u64) -> Self {
        Self {
            value,
            stream: PhantomData,
        }
    }
}

#[derive(
    ergonomics::Clone,
    ergonomics::Copy,
    ergonomics::PartialEq,
    ergonomics::Eq,
    ergonomics::PartialOrd,
    ergonomics::Ord,
    ergonomics::Value,
)]
#[value(from, as_ref)]
struct Term(u64);

#[derive(ergonomics::Builder, ergonomics::Access)]
struct Record {
    #[get(copy)]
    offset: Offset<Audit>,
    #[builder(default = Term::from(1))]
    #[get(copy)]
    term: Term,
    #[builder(into)]
    #[get(deref)]
    payload: String,
}

fn main() {
    let mut log = BTreeMap::new();
    for (position, payload) in [(30, "delivered"), (10, "created"), (20, "accepted")] {
        let record = Record::builder()
            .offset(Offset::new(position))
            .payload(payload)
            .build();
        log.insert(record.offset(), record);
    }

    let resume_at = Offset::<Audit>::new(20);
    let replay: Vec<_> = log.range(resume_at..).collect();
    assert_eq!(
        replay
            .iter()
            .map(|(offset, _)| offset.value())
            .collect::<Vec<_>>(),
        [20, 30]
    );
    for (offset, record) in replay {
        println!(
            "Offset {}, term {}: {}",
            offset.value(),
            record.term().as_ref(),
            record.payload(),
        );
    }

    let (first, _) = log.first_key_value().expect("the log has records");
    assert_eq!(first.value(), 10);
    assert!(Term::from(1) < Term::from(2));
    println!(
        "Replay starts at {}; earliest offset is {}",
        resume_at.value(),
        first.value()
    );
}
