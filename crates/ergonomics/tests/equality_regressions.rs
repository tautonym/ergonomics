//! Independent consumer checks for recursive, unsized, and mixed trait bounds.

use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::marker::PhantomData;

trait ItemSource {
    type Item;
}

struct TextSource;

impl ItemSource for TextSource {
    type Item = String;
}

#[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::Hash)]
#[partial_eq(bound(S::Item: core::cmp::PartialEq))]
#[eq(bound(S::Item: core::cmp::Eq))]
#[hash(bound(S::Item: core::hash::Hash))]
struct Chain<S>
where
    S: ItemSource,
{
    item: S::Item,
    next: Option<Box<Self>>,
}

fn chain(child: &str) -> Chain<TextSource> {
    Chain {
        item: String::from("root"),
        next: Some(Box::new(Chain {
            item: child.into(),
            next: None,
        })),
    }
}

fn hash_of<T: Hash + ?Sized>(value: &T) -> u64 {
    let mut state = DefaultHasher::new();
    value.hash(&mut state);
    state.finish()
}

#[test]
fn recursive_self_uses_explicit_associated_bounds_and_retains_the_original_where_clause() {
    // TextSource itself implements none of the selected key traits. The
    // original ItemSource bound and selected associated-item bounds suffice.
    let first = chain("leaf");
    let same = chain("leaf");
    let different = chain("branch");

    assert!(first == same);
    assert!(first != different);
    assert_eq!(hash_of(&first), hash_of(&same));

    let keys = HashSet::from([first, different]);
    assert_eq!(keys.len(), 2);
    assert!(keys.contains(&same));
    assert!(!keys.contains(&chain("absent")));
}

#[derive(ergonomics::PartialEq, ergonomics::Eq, ergonomics::Hash)]
struct Tail<T: ?Sized>(T);

fn require_key<T: Eq + Hash + ?Sized>() {}

#[test]
fn the_owner_itself_may_be_unsized_without_a_sized_requirement_in_the_eq_proof() {
    require_key::<Tail<str>>();
    require_key::<Tail<[u8]>>();

    let first = Tail([1_u8, 2, 3]);
    let same = Tail([1_u8, 2, 3]);
    let different = Tail([1_u8, 2, 4]);
    let first: &Tail<[u8]> = &first;
    let same: &Tail<[u8]> = &same;
    let different: &Tail<[u8]> = &different;

    assert!(first == same);
    assert!(first != different);
    assert_eq!(hash_of(first), hash_of(same));
}

// This policy type intentionally has neither Eq nor Hash.
#[derive(PartialEq)]
struct PartialTag(f64);

#[derive(PartialEq, ergonomics::Eq, ergonomics::Hash)]
struct ExistingEquality<Tag> {
    value: u64,
    tag: PhantomData<Tag>,
}

fn identifier(value: u64) -> ExistingEquality<PartialTag> {
    ExistingEquality {
        value,
        tag: PhantomData,
    }
}

#[test]
fn eq_respects_an_existing_partial_eq_impl_without_requiring_eq_or_hash_on_its_tag() {
    // Built-in PartialEq imposes Tag: PartialEq. The new Eq impl must retain
    // that owner prerequisite without adding Tag: Eq, and Hash follows the
    // u64/PhantomData field implementations without asking Tag for Hash.
    let mut entries = HashMap::new();
    entries.insert(identifier(42), "retained");

    assert_eq!(entries.get(&identifier(42)), Some(&"retained"));
    assert_eq!(entries.get(&identifier(7)), None);
    assert_eq!(entries.insert(identifier(42), "updated"), Some("retained"));
    assert_eq!(entries.len(), 1);
}
