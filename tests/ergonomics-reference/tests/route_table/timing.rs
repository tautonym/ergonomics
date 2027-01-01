use ergonomics_reference::route_table::{RouteError, RouteTable};
use std::cell::Cell;

struct Namespace<'a> {
    conversions: &'a Cell<usize>,
    text: String,
}

impl From<Namespace<'_>> for String {
    fn from(value: Namespace<'_>) -> Self {
        value.conversions.set(value.conversions.get() + 1);
        value.text
    }
}

struct Routes<'a> {
    conversions: &'a Cell<usize>,
}

impl IntoIterator for Routes<'_> {
    type Item = (&'static str, u16);
    type IntoIter = std::array::IntoIter<Self::Item, 1>;

    fn into_iter(self) -> Self::IntoIter {
        self.conversions.set(self.conversions.get() + 1);
        [("api", 8080)].into_iter()
    }
}

#[test]
fn abandoning_a_builder_does_not_convert_inputs_or_run_policy() {
    let namespaces = Cell::new(0);
    let iterators = Cell::new(0);
    let policies = Cell::new(0);
    let builder = RouteTable::builder()
        .namespace(Namespace {
            conversions: &namespaces,
            text: "services".into(),
        })
        .routes(Routes {
            conversions: &iterators,
        })
        .allow(|_| {
            policies.set(policies.get() + 1);
            true
        });
    assert_eq!(
        (namespaces.get(), iterators.get(), policies.get()),
        (0, 0, 0)
    );
    drop(builder);
    assert_eq!(
        (namespaces.get(), iterators.get(), policies.get()),
        (0, 0, 0)
    );
}

#[test]
fn namespace_and_capacity_checks_precede_iterator_conversion() {
    let namespaces = Cell::new(0);
    let iterators = Cell::new(0);
    let invalid = RouteTable::builder()
        .namespace(Namespace {
            conversions: &namespaces,
            text: " \t".into(),
        })
        .routes(Routes {
            conversions: &iterators,
        })
        .allow(|_| true)
        .capacity(0)
        .build();
    assert_eq!(invalid, Err(RouteError::BlankNamespace));
    assert_eq!((namespaces.get(), iterators.get()), (1, 0));
    let zero = RouteTable::builder()
        .namespace("services")
        .routes(Routes {
            conversions: &iterators,
        })
        .allow(|_| true)
        .capacity(0)
        .build();
    assert_eq!(zero, Err(RouteError::ZeroCapacity));
    assert_eq!(iterators.get(), 0);
}

#[test]
fn completed_construction_moves_the_owned_namespace_without_reallocation() {
    let conversions = Cell::new(0);
    let text = String::from("services");
    let pointer = text.as_ptr();
    let table = RouteTable::builder()
        .namespace(Namespace {
            conversions: &conversions,
            text,
        })
        .routes([("api", 8080)])
        .allow(|_| true)
        .build()
        .unwrap();
    assert_eq!(conversions.get(), 1);
    assert_eq!(table.namespace().as_ptr(), pointer);
}
