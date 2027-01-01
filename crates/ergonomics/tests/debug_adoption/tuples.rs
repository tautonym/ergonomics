use core::fmt;

struct Opaque(u8);
struct View {
    count: usize,
    ready: bool,
}

fn summary<T>(values: &[T]) -> View {
    View {
        count: values.len(),
        ready: !values.is_empty(),
    }
}

#[derive(ergonomics::Debug)]
#[debug(explicit)]
struct Registry<T>(
    #[debug(summary = summary::<T>, flatten(count, ready))] Vec<T>,
    #[debug(omit)] Opaque,
);

struct Expected<'a>(&'a Registry<Opaque>);

impl fmt::Debug for Expected<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Registry")
            .field("count", &self.0 .0.len())
            .field("ready", &!self.0 .0.is_empty())
            .finish()
    }
}

#[test]
fn tuple_registry_matches_handwritten_named_formatting_and_flags() {
    let value = Registry(vec![Opaque(7), Opaque(9)], Opaque(11));
    let expected = Expected(&value);
    assert_eq!(format!("{value:?}"), "Registry { count: 2, ready: true }");
    assert_eq!(format!("{value:?}"), format!("{expected:?}"));
    assert_eq!(format!("{value:#?}"), format!("{expected:#?}"));
    assert_eq!(format!("{value:x?}"), format!("{expected:x?}"));
    assert_eq!(format!("{value:#X?}"), format!("{expected:#X?}"));
    assert_eq!((value.0[0].0, value.0[1].0, value.1 .0), (7, 9, 11));
}

#[derive(ergonomics::Debug)]
enum Event<T> {
    Tuple(
        #[debug(summary = summary::<T>, flatten(count))] Vec<T>,
        #[debug(skip)] Opaque,
    ),
    Named {
        #[debug(summary = summary::<T>, flatten(ready))]
        entries: Vec<T>,
        #[debug(omit)]
        hidden: Opaque,
    },
    Idle,
}

#[test]
fn tuple_and_named_variants_keep_their_own_selected_labels_and_skip_policy() {
    let tuple = Event::Tuple(vec![Opaque(4)], Opaque(8));
    let named = Event::Named {
        entries: vec![Opaque(9)],
        hidden: Opaque(3),
    };
    assert_eq!(format!("{tuple:?}"), "Tuple { count: 1, .. }");
    assert_eq!(format!("{named:?}"), "Named { ready: true }");
    assert_eq!(format!("{:?}", Event::<Opaque>::Idle), "Idle");
    if let Event::Tuple(entries, hidden) = tuple {
        assert_eq!((entries[0].0, hidden.0), (4, 8));
    }
    if let Event::Named { entries, hidden } = named {
        assert_eq!((entries[0].0, hidden.0), (9, 3));
    }
}

#[derive(ergonomics::Debug)]
#[debug(non_exhaustive)]
struct Groups<T>(
    #[debug(summary = summary::<T>, flatten(ready))] Vec<T>,
    #[debug(omit)] Opaque,
    #[debug(summary = summary::<T>, flatten(count))] Vec<T>,
);

#[test]
fn multiple_tuple_groups_use_selection_order_and_explicit_nonexhaustive_finish() {
    let value = Groups(vec![Opaque(2)], Opaque(3), vec![Opaque(4), Opaque(5)]);
    assert_eq!(format!("{value:?}"), "Groups { ready: true, count: 2, .. }");
    assert_eq!((value.0.len(), value.1 .0, value.2.len()), (1, 3, 2));
}
