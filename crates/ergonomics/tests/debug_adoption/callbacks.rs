use core::cell::Cell;
use core::fmt;

struct Opaque;

struct Input<'a, T, const N: usize> {
    name: &'a str,
    values: [T; N],
    calls: &'a Cell<usize>,
    drops: &'a Cell<usize>,
}

struct View<'a> {
    name: &'a str,
    count: usize,
    drops: &'a Cell<usize>,
}

impl Drop for View<'_> {
    fn drop(&mut self) {
        self.drops.set(self.drops.get() + 1);
    }
}

fn summarize<'a, T, const N: usize>(input: &Input<'a, T, N>) -> View<'a> {
    input.calls.set(input.calls.get() + 1);
    View {
        name: input.name,
        count: input.values.len(),
        drops: input.drops,
    }
}

#[derive(ergonomics::Debug)]
struct Snapshot<'a, T, const N: usize> {
    #[debug(summary = summarize::<T, { N }>, flatten(name, count))]
    input: Input<'a, T, N>,
}

struct Expected<'a>(&'a Snapshot<'a, Opaque, 2>);

impl fmt::Debug for Expected<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Snapshot")
            .field("name", &self.0.input.name)
            .field("count", &self.0.input.values.len())
            .finish()
    }
}

#[test]
fn private_callback_and_selected_view_members_are_live_without_extra_execution() {
    let calls = Cell::new(0);
    let drops = Cell::new(0);
    let value = Snapshot {
        input: Input {
            name: "workers",
            values: [Opaque, Opaque],
            calls: &calls,
            drops: &drops,
        },
    };
    assert_eq!((calls.get(), drops.get()), (0, 0));
    let expected = Expected(&value);
    assert_eq!(format!("{value:?}"), format!("{expected:?}"));
    assert_eq!((calls.get(), drops.get()), (1, 1));
    assert_eq!(format!("{value:#?}"), format!("{expected:#?}"));
    assert_eq!(format!("{value:x?}"), format!("{expected:x?}"));
    assert_eq!(format!("{value:#X?}"), format!("{expected:#X?}"));
    assert_eq!((calls.get(), drops.get()), (4, 4));
    assert_eq!(value.input.values.len(), 2);
}

fn count<T, const N: usize>(values: &[T]) -> impl fmt::Debug {
    values.len() + N
}

trait Project<const N: usize> {
    fn unit(bytes: &[u8; N]);
}

#[derive(ergonomics::Debug)]
struct Generic<'a, T, const N: usize> {
    #[debug(summary = count::<T, { N }>)]
    values: Vec<T>,
    #[debug(summary = Self::borrow)]
    name: &'a str,
    #[debug(summary = <Self as Project<N>>::unit)]
    bytes: [u8; N],
    #[debug(summary = Self::result)]
    status: Result<u8, &'a str>,
}

impl<'a, T, const N: usize> Generic<'a, T, N> {
    fn borrow(value: &&'a str) -> &'a str {
        value
    }

    fn result(value: &Result<u8, &'a str>) -> Result<u8, &'a str> {
        *value
    }
}

impl<T, const N: usize> Project<N> for Generic<'_, T, N> {
    fn unit(_: &[u8; N]) {}
}

#[test]
fn private_self_and_qualified_paths_keep_borrowed_opaque_unit_and_result_outputs() {
    let value = Generic {
        values: vec![Opaque, Opaque],
        name: "borrowed",
        bytes: [1, 2],
        status: Ok(3),
    };
    assert_eq!(
        format!("{value:?}"),
        "Generic { values: 4, name: \"borrowed\", bytes: (), status: Ok(3) }"
    );
    assert_eq!(value.values.len(), 2);
    assert_eq!(value.name, "borrowed");
    assert_eq!(value.bytes, [1, 2]);
    assert_eq!(value.status, Ok(3));
}

fn size<T: AsRef<[u8]> + ?Sized>(value: &T) -> impl fmt::Debug {
    value.as_ref().len()
}

#[derive(ergonomics::Debug)]
struct Tail<T: ?Sized>(#[debug(summary = size::<T>)] T)
where
    T: AsRef<[u8]>;

#[test]
fn private_summary_preserves_unsized_sources_and_authored_where_bounds() {
    let value: Box<Tail<[u8]>> = Box::new(Tail([1, 2, 3]));
    assert_eq!(format!("{value:?}"), "Tail(3)");
    assert_eq!(value.0.len(), 3);
}
