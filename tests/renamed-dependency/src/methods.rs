//! Generated methods do not depend on the dependency's Cargo name.

#![deny(warnings)]
#![forbid(unsafe_code)]

pub struct Sequence {
    next: u16,
}

#[ease::method]
pub const fn current(sequence: &Sequence) -> u16 {
    sequence.next
}

#[ease::method]
pub const fn advance(sequence: &mut Sequence) -> u16 {
    sequence.next += 1;
    sequence.next
}

#[ease::method]
pub const fn finish(sequence: Sequence) -> u16 {
    sequence.next
}

#[ease::method(name = r#type)]
pub fn describe<'sequence>(sequence: &'sequence Sequence, key: &str) -> Option<&'sequence u16> {
    (key == "next").then_some(&sequence.next)
}

#[ease::method]
pub fn offset<T, const N: usize>(sequence: &Sequence, offset: T) -> (T, usize) {
    (offset, sequence.next as usize + N)
}

pub const FINISHED: u16 = {
    let mut sequence = Sequence { next: 2 };
    sequence.advance();
    assert!(sequence.current() == 3);
    sequence.finish()
};

pub fn exercise() -> bool {
    let mut sequence = Sequence { next: 7 };
    advance(&mut sequence);
    let exact: fn(&Sequence) -> u16 = Sequence::current;
    exact(&sequence) == current(&sequence)
        && sequence.r#type("next") == describe(&sequence, "next")
        && sequence.offset::<_, 5>(11_u8) == (11, 13)
        && FINISHED == 3
}
