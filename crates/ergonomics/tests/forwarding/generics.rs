#[derive(Clone, Copy)]
struct Slot<T> {
    value: T,
}

#[derive(Clone, Copy)]
struct Record<T> {
    slot: Slot<T>,
}

#[ergonomics::forward(fields = slot, copy)]
impl<T> Record<T> {
    fn value(self) -> T
    where
        T: Copy;
}

#[ergonomics::forward(fields = slot, borrow)]
impl<T> Record<T> {
    #[forward(field = value)]
    fn view<'view>(&'view self) -> &'view T
    where
        T: 'view;
}

#[test]
fn authored_copy_bounds_stay_on_the_selected_method() {
    let copyable = Record {
        slot: Slot { value: 17_u64 },
    };
    assert_eq!(copyable.value(), 17);
    assert_eq!(*copyable.view(), 17);

    let move_only = Record {
        slot: Slot {
            value: String::from("still borrowable"),
        },
    };
    assert_eq!(move_only.view(), "still borrowable");
    assert!(std::ptr::eq(move_only.view(), &move_only.slot.value));
}

struct Borrowed<'a, T: ?Sized, const N: usize> {
    context: &'a T,
    bytes: &'a [u8; N],
}

struct Envelope<'a, T: ?Sized, const N: usize> {
    inner: Borrowed<'a, T, N>,
    label: String,
}

#[ergonomics::forward(fields = inner, copy)]
impl<'a, T: ?Sized, const N: usize> Envelope<'a, T, N>
where
    T: 'a,
{
    const fn context(&self) -> &'a T;

    const fn bytes(&self) -> &'a [u8; N];

    #[forward(field = bytes)]
    fn slice(&self) -> &'a [u8];

    #[forward(field = context)]
    fn short_context(&self) -> &T;
}

#[test]
fn copied_references_retain_the_stored_lifetime() {
    let context = String::from("source");
    let bytes = [21, 34, 55];
    let (retained_context, retained_bytes) = {
        let envelope = Envelope {
            inner: Borrowed {
                context: context.as_str(),
                bytes: &bytes,
            },
            label: "owner".into(),
        };
        assert_eq!(envelope.label, "owner");
        assert_eq!(envelope.short_context(), "source");
        assert!(std::ptr::eq(envelope.slice(), &bytes[..]));
        (envelope.context(), envelope.bytes())
    };
    assert_eq!(retained_context, "source");
    assert!(std::ptr::eq(retained_bytes, &bytes));
}

trait Source {
    type Value;
}

struct Number;

impl Source for Number {
    type Value = u32;
}

struct Associated<S: Source> {
    nested: Slot<S::Value>,
}

#[ergonomics::forward(fields = nested, copy)]
impl<S: Source> Associated<S> {
    fn value(&self) -> S::Value
    where
        S::Value: Copy;
}

#[test]
fn associated_field_types_use_the_declared_output_bound() {
    let source = Associated::<Number> {
        nested: Slot { value: 89 },
    };
    assert_eq!(source.value(), 89);
}

type OptionalView<'a> = Option<&'a str>;

struct OptionalFields<'a> {
    value: Option<&'a str>,
}

struct OptionalOwner<'a> {
    inner: OptionalFields<'a>,
}

#[ergonomics::forward(fields = inner, copy)]
impl OptionalOwner<'_> {
    fn value(&self) -> Option<&str>;

    #[forward(field = value)]
    fn alias(&self) -> OptionalView<'_>;
}

#[test]
fn nested_and_aliased_elided_lifetimes_remain_authored_rust() {
    for value in [None, Some("nested view")] {
        let owner = OptionalOwner {
            inner: OptionalFields { value },
        };
        assert_eq!(owner.value(), value);
        assert_eq!(owner.alias(), value);
    }
}
