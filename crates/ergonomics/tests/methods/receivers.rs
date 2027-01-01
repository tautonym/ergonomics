struct Counter {
    value: u32,
}

#[ergonomics::method]
const fn read(counter: &Counter) -> u32 {
    counter.value
}

#[ergonomics::method]
const fn increment(counter: &mut Counter, amount: u32) -> u32 {
    counter.value += amount;
    counter.value
}

#[ergonomics::method]
const fn finish(counter: Counter) -> u32 {
    counter.value
}

const SHARED: u32 = Counter { value: 5 }.read();
const MUTATED: u32 = {
    let mut counter = Counter { value: 7 };
    counter.increment(3)
};
const CONSUMED: u32 = Counter { value: 13 }.finish();
const COMPOSED: u32 = {
    let mut counter = Counter { value: SHARED };
    counter.increment(MUTATED);
    counter.finish()
};
const FREE_FUNCTIONS: u32 = {
    let mut counter = Counter { value: 5 };
    increment(&mut counter, 10);
    assert!(read(&counter) == 15);
    finish(counter)
};

#[test]
fn all_receiver_forms_are_usable_in_const_evaluation() {
    assert_eq!((SHARED, MUTATED, CONSUMED, COMPOSED), (5, 10, 13, 15));
    assert_eq!(FREE_FUNCTIONS, COMPOSED);
}

#[test]
fn exact_function_pointers_preserve_borrow_mutation_and_moves() {
    let shared: fn(&Counter) -> u32 = Counter::read;
    let mutable: fn(&mut Counter, u32) -> u32 = Counter::increment;
    let owned: fn(Counter) -> u32 = Counter::finish;
    let mut counter = Counter { value: 17 };
    assert_eq!(shared(&counter), read(&counter));
    assert_eq!(mutable(&mut counter, 2), 19);
    assert_eq!(increment(&mut counter, 4), 23);
    assert_eq!(owned(counter), finish(Counter { value: 23 }));
}
