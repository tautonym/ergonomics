use core::cell::Cell;

trait Reading {
    fn value(&self) -> usize;
}

struct Counter(Cell<usize>);

impl Reading for Counter {
    fn value(&self) -> usize {
        self.0.get()
    }
}

struct Borrowed<'a>(&'a [u8]);

impl Reading for Borrowed<'_> {
    fn value(&self) -> usize {
        self.0.len()
    }
}

#[derive(ergonomics::FieldGroup)]
#[group(name = all, item = &dyn Reading, count = COUNT)]
#[group(name = mutable, item = &dyn Reading, count = MUTABLE_COUNT)]
struct Readings<'a, T: Reading> {
    #[group(all, mutable)]
    requests: Counter,
    ignored: usize,
    #[group(all)]
    bytes: Borrowed<'a>,
    #[group(all)]
    extra: T,
    drops: &'a Cell<usize>,
}

impl<T: Reading> Drop for Readings<'_, T> {
    fn drop(&mut self) {
        self.drops.set(self.drops.get() + 1);
    }
}

#[test]
fn heterogeneous_nonstatic_views_borrow_the_original_fields_in_order() {
    let payload = vec![1, 2, 3];
    let drops = Cell::new(0);
    let readings = Readings {
        requests: Counter(Cell::new(7)),
        ignored: 99,
        bytes: Borrowed(&payload),
        extra: Counter(Cell::new(11)),
        drops: &drops,
    };
    let all = readings.all();
    assert_eq!(Readings::<Counter>::COUNT, 3);
    assert_eq!(Readings::<Counter>::MUTABLE_COUNT, 1);
    assert_eq!(all.map(Reading::value), [7, 3, 11]);
    assert_eq!(
        core::ptr::from_ref(all[0]).cast::<()>(),
        core::ptr::from_ref(&readings.requests).cast()
    );
    assert_eq!(
        core::ptr::from_ref(all[1]).cast::<()>(),
        core::ptr::from_ref(&readings.bytes).cast()
    );
    assert_eq!(
        core::ptr::from_ref(all[2]).cast::<()>(),
        core::ptr::from_ref(&readings.extra).cast()
    );
    assert_eq!(readings.ignored, 99);
    readings.requests.0.set(13);
    assert_eq!(all[0].value(), 13);
    assert_eq!(readings.mutable()[0].value(), 13);
    assert_eq!(drops.get(), 0);
    drop(readings);
    assert_eq!(drops.get(), 1);
}

#[derive(ergonomics::FieldGroup)]
#[group(name = tails, item = &T, count = COUNT)]
struct Unsized<T: ?Sized> {
    #[group(tails)]
    tail: T,
}

#[test]
fn generic_unsized_fields_need_no_generated_sized_or_clone_bound() {
    let boxed: Box<Unsized<[u8]>> = Box::new(Unsized { tail: [2, 3, 5] });
    let tails = boxed.tails();
    assert_eq!(Unsized::<[u8]>::COUNT, 1);
    assert_eq!(tails[0], [2, 3, 5]);
    assert!(core::ptr::eq(tails[0], &boxed.tail));
}

#[derive(ergonomics::FieldGroup)]
#[group(name = text, item = &'_ str)]
struct Text {
    #[group(text)]
    value: String,
}

#[test]
fn direct_field_borrows_use_normal_coercions() {
    let text = Text {
        value: String::from("ordinary coercion"),
    };
    assert_eq!(text.text(), ["ordinary coercion"]);
    assert!(core::ptr::eq(text.text()[0], text.value.as_str()));
}
