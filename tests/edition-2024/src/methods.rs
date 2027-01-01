//! Inherent method expansion under Rust 2024 and denied warnings.

#![deny(warnings)]
#![forbid(unsafe_code)]

pub struct Counter {
    value: u32,
}

#[ergonomics::method]
pub const fn value(counter: &Counter) -> u32 {
    counter.value
}

#[ergonomics::method]
pub const fn increment(counter: &mut Counter, increment: u32) {
    counter.value += increment;
}

#[ergonomics::method]
pub const fn finish(mut counter: Counter, mut extra: u32) -> u32 {
    extra += 1;
    counter.value += extra;
    counter.value
}

#[ergonomics::method(name = r#gen)]
pub fn generate<const N: usize>(counter: &Counter, add: impl Into<u32>) -> [u32; N] {
    [counter.value + add.into(); N]
}

#[ergonomics::method]
pub fn selected<'counter>(counter: &'counter Counter, key: &str) -> Option<&'counter u32> {
    (key == "value").then_some(&counter.value)
}

pub const FINISHED: u32 = {
    let mut counter = Counter { value: 3 };
    counter.increment(5);
    assert!(counter.value() == 8);
    counter.finish(1)
};

pub fn exercise() -> bool {
    let mut counter = Counter { value: 7 };
    increment(&mut counter, 2);
    let exact: fn(&Counter) -> u32 = Counter::value;
    exact(&counter) == value(&counter)
        && counter.r#gen::<2>(3_u8) == generate::<2>(&counter, 3_u8)
        && counter.selected("value") == selected(&counter, "value")
        && FINISHED == 10
}
