use ergonomics_reference::route_table::{RouteError, RouteTable};
use std::cell::Cell;

#[test]
fn named_construction_matches_direct_calls_and_borrows_exact_route_names() {
    let api = String::from(" api ");
    let admin = String::from("admin");
    let routes = [(api.as_str(), 8080), (admin.as_str(), 9090)];
    let direct = RouteTable::new(" services ", routes, |_| true, 8).unwrap();
    let named = RouteTable::builder()
        .allow(|_| true)
        .routes(routes)
        .namespace(String::from(" services "))
        .build()
        .unwrap();
    assert_eq!(named, direct);
    assert_eq!(named.namespace(), " services ");
    let (stored, port) = named.routes().get_key_value(api.as_str()).unwrap();
    assert!(std::ptr::eq(*stored, api.as_str()));
    assert_eq!(*port, 8080);
    assert_eq!(named.port("api"), None);
    assert_eq!(named.port("missing"), None);
}

#[test]
fn route_validation_precedes_the_callers_policy() {
    let called = Cell::new(0);
    let check = |routes, expected| {
        called.set(0);
        let result = RouteTable::builder()
            .namespace("services")
            .routes(routes)
            .allow(|_| {
                called.set(called.get() + 1);
                true
            })
            .build();
        assert_eq!(result, Err(expected));
        assert_eq!(called.get(), 0);
    };
    check([(" ", 0)], RouteError::BlankRoute { index: 0 });
    check([("api", 0)], RouteError::ZeroPort { index: 0 });
}

#[test]
fn duplicate_names_reject_before_a_second_policy_call() {
    let mut visited = Vec::new();
    let result = RouteTable::builder()
        .namespace("services")
        .routes([("api", 8080), ("api", 9090), ("admin", 7070)])
        .allow(|name| {
            visited.push(name);
            true
        })
        .build();
    assert_eq!(result, Err(RouteError::DuplicateRoute { index: 1 }));
    assert_eq!(visited, ["api"]);
}

#[test]
fn policy_rejection_retains_authored_effects_and_stops_before_later_routes() {
    let mut visited = Vec::new();
    let result = RouteTable::builder()
        .namespace("services")
        .routes([("api", 8080), ("admin", 9090), ("later", 7070)])
        .allow(|name| {
            visited.push(name);
            name != "admin"
        })
        .build();
    assert_eq!(result, Err(RouteError::DeniedRoute { index: 1 }));
    assert_eq!(visited, ["api", "admin"]);
}

#[test]
fn capacity_bounds_iteration_and_precedes_excess_route_validation() {
    let consumed = Cell::new(0);
    let checked = Cell::new(0);
    let routes = [("api", 8080), ("admin", 9090), (" ", 0), ("later", 1)]
        .into_iter()
        .inspect(|_| consumed.set(consumed.get() + 1));
    let result = RouteTable::builder()
        .namespace("services")
        .routes(routes)
        .allow(|_| {
            checked.set(checked.get() + 1);
            true
        })
        .capacity(2)
        .build();
    assert_eq!(result, Err(RouteError::CapacityExceeded { capacity: 2 }));
    assert_eq!(consumed.get(), 3);
    assert_eq!(checked.get(), 2);
}

#[test]
fn empty_tables_reject_and_default_or_explicit_capacities_are_used() {
    let empty = RouteTable::builder()
        .namespace("services")
        .routes([])
        .allow(|_| true)
        .build();
    assert_eq!(empty, Err(RouteError::EmptyTable));
    let names = ["a", "b", "c", "d", "e", "f", "g", "h", "i"];
    let default = RouteTable::builder()
        .namespace("services")
        .routes(names.into_iter().map(|name| (name, 8080)))
        .allow(|_| true)
        .build();
    assert_eq!(
        default,
        Err(RouteError::CapacityExceeded {
            capacity: RouteTable::DEFAULT_CAPACITY
        })
    );
    let larger = RouteTable::builder()
        .namespace("services")
        .routes(names.into_iter().map(|name| (name, 8080)))
        .allow(|_| true)
        .capacity(9)
        .build()
        .unwrap();
    assert_eq!(larger.routes().len(), 9);
}
