//! Ownership scenarios.

use super::*;

fn collection_contract<T>() -> Vec<String>
where
    T: AsRef<str> + Clone + Debug + Eq + Hash + Ord + FromStr,
    T::Err: Debug,
{
    let names: Vec<T> = [
        "Raft.Example",
        "raft.example",
        "0:0:0:0:0:0:0:1",
        "::1",
        "127.0.0.1",
        "a.example",
    ]
    .into_iter()
    .map(|text| text.parse().unwrap())
    .collect();
    assert_eq!(names[0], names[1]);
    assert_eq!(names[2], names[3]);
    assert_eq!(names.iter().cloned().collect::<HashSet<_>>().len(), 4);
    names
        .into_iter()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .map(|name| name.as_ref().to_owned())
        .collect()
}

#[test]
fn canonical_equality_hashing_and_ordering_keep_collection_behavior() {
    let expected = ["127.0.0.1", "::1", "a.example", "raft.example"];
    let before = collection_contract::<original::TlsServerName>();
    let after = collection_contract::<adapted::TlsServerName>();
    assert_eq!(before, expected);
    assert_eq!(after, expected);
}

fn ownership_contract<T>()
where
    T: AsRef<str> + Clone + FromStr,
    T::Err: Debug,
{
    let name: T = {
        let mut input = String::from("RaFt.Example");
        let name = input.parse().unwrap();
        assert_eq!(input, "RaFt.Example");
        input.clear();
        name
    };
    let clone = name.clone();
    assert!(std::ptr::eq(name.as_ref(), clone.as_ref()));
    drop(name);
    assert_eq!(clone.as_ref(), "raft.example");
}

#[test]
fn owned_construction_and_shared_arc_cloning_are_preserved() {
    ownership_contract::<original::TlsServerName>();
    ownership_contract::<adapted::TlsServerName>();
}

#[test]
fn inherent_and_generated_borrows_point_at_the_same_string() {
    let before = original::TlsServerName::new("RaFt.Example").unwrap();
    let after = adapted::TlsServerName::new("RaFt.Example").unwrap();
    assert!(std::ptr::eq(before.as_str(), before.as_ref()));
    assert!(std::ptr::eq(after.as_str(), after.as_ref()));
    assert_eq!(before.as_str(), after.as_str());
    assert_eq!(format!("{before:?}"), format!("{after:?}"));
}
