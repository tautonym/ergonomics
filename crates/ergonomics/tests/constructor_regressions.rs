//! Consumer regressions for constructor target identity and stored lifetimes.

struct Checksum(usize);

#[ergonomics::builder]
impl<'a> Checksum {
    #[builder]
    fn new(bytes: &'a [u8], note: Option<&'a str>) -> Self {
        Self(bytes.iter().map(|byte| usize::from(*byte)).sum::<usize>() + note.map_or(0, str::len))
    }
}

#[test]
fn an_impl_lifetime_used_only_by_inputs_is_tracked_without_borrowing_the_output() {
    let checksum = {
        let bytes = vec![2, 4, 6];
        let note = String::from("memo");
        Checksum::builder().bytes(&bytes).note(&note).build()
    };
    assert_eq!(checksum.0, 16);
}

mod qualified {
    pub(crate) struct Packet<T, const VERSION: u8> {
        pub(crate) payload: T,
        pub(crate) sequence: usize,
    }
}

// A different local type deliberately shares the owner's final path segment.
// Neither the generated entry nor its final call may target this type.
struct Packet;

#[ergonomics::builder]
impl<const N: usize> qualified::Packet<[u8; N], 2> {
    const DEFAULT_SEQUENCE: usize = N + 2;

    #[builder]
    pub(crate) fn new(
        payload: [u8; N],
        #[builder(default = Self::DEFAULT_SEQUENCE)] sequence: usize,
    ) -> Result<Self, &'static str> {
        if N == 0 {
            return Err("empty packet");
        }
        Ok(Self { payload, sequence })
    }
}

#[test]
fn qualified_specialization_keeps_nested_const_arguments_and_the_actual_owner() {
    let _different_local_type = Packet;
    let packet: qualified::Packet<[u8; 3], 2> = qualified::Packet::builder()
        .payload([1, 2, 3])
        .build()
        .unwrap();
    assert_eq!(packet.payload, [1, 2, 3]);
    assert_eq!(packet.sequence, 5);

    let rejected = qualified::Packet::<[u8; 0], 2>::builder()
        .payload([])
        .build();
    assert!(matches!(rejected, Err("empty packet")));
}

enum Entry<'a, T> {
    Empty(&'a str),
    Value { label: &'a str, value: T },
}

#[ergonomics::builder]
impl<'a, T> Entry<'a, T> {
    #[builder]
    fn new(label: &'a str, value: Option<T>) -> Self {
        match value {
            Some(value) => Self::Value { label, value },
            None => Self::Empty(label),
        }
    }
}

#[test]
fn an_enum_constructor_selects_its_own_representation_from_the_finalized_inputs() {
    let label = String::from("sample");
    let empty = Entry::<u8>::builder().label(label.as_str()).build();
    let present = Entry::builder().label(label.as_str()).value(7_u8).build();

    assert!(matches!(empty, Entry::Empty("sample")));
    assert!(matches!(
        present,
        Entry::Value {
            label: "sample",
            value: 7,
        }
    ));
}
