use ergonomics::{Builder, With};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

#[derive(With)]
struct Options {
    #[with]
    retries: u8,
    #[with(name = labeled, into)]
    label: String,
    #[with(some, into)]
    note: Option<String>,
    untouched: String,
}

#[test]
fn selected_methods_replace_values_and_preserve_unselected_fields() {
    let value = Options {
        retries: 1,
        label: String::from("old"),
        note: None,
        untouched: String::from("retained"),
    }
    .with_retries(4)
    .labeled("worker")
    .with_note("explanation");

    assert_eq!(value.retries, 4);
    assert_eq!(value.label, "worker");
    assert_eq!(value.note.as_deref(), Some("explanation"));
    assert_eq!(value.untouched, "retained");
}

#[test]
fn a_with_method_can_replace_the_same_field_more_than_once() {
    let value = Options {
        retries: 0,
        label: String::new(),
        note: None,
        untouched: String::new(),
    }
    .with_retries(1)
    .with_retries(2);
    assert_eq!(value.retries, 2);
}

struct Resource {
    id: u8,
    drops: Arc<AtomicUsize>,
}

impl Drop for Resource {
    fn drop(&mut self) {
        self.drops.fetch_add(1, Ordering::SeqCst);
    }
}

#[derive(With)]
struct Owner {
    #[with]
    resource: Resource,
    retained: Resource,
    owner_drops: Arc<AtomicUsize>,
}

impl Drop for Owner {
    fn drop(&mut self) {
        self.owner_drops.fetch_add(1, Ordering::SeqCst);
    }
}

#[test]
fn replacement_drops_the_old_field_once_without_reconstructing_a_drop_owner() {
    let old_drops = Arc::new(AtomicUsize::new(0));
    let new_drops = Arc::new(AtomicUsize::new(0));
    let retained_drops = Arc::new(AtomicUsize::new(0));
    let owner_drops = Arc::new(AtomicUsize::new(0));

    let value = Owner {
        resource: Resource {
            id: 1,
            drops: Arc::clone(&old_drops),
        },
        retained: Resource {
            id: 2,
            drops: Arc::clone(&retained_drops),
        },
        owner_drops: Arc::clone(&owner_drops),
    }
    .with_resource(Resource {
        id: 3,
        drops: Arc::clone(&new_drops),
    });

    assert_eq!(old_drops.load(Ordering::SeqCst), 1);
    assert_eq!(new_drops.load(Ordering::SeqCst), 0);
    assert_eq!(retained_drops.load(Ordering::SeqCst), 0);
    assert_eq!(owner_drops.load(Ordering::SeqCst), 0);
    assert_eq!(value.resource.id, 3);
    assert_eq!(value.retained.id, 2);

    drop(value);
    assert_eq!(old_drops.load(Ordering::SeqCst), 1);
    assert_eq!(new_drops.load(Ordering::SeqCst), 1);
    assert_eq!(retained_drops.load(Ordering::SeqCst), 1);
    assert_eq!(owner_drops.load(Ordering::SeqCst), 1);
}

#[derive(With)]
struct ConstOptions {
    #[with(const_fn)]
    enabled: bool,
    #[with(some, const_fn)]
    limit: Option<u8>,
}

const OPTIONS: ConstOptions = ConstOptions {
    enabled: false,
    limit: None,
}
.with_enabled(true)
.with_limit(9);

#[test]
fn requested_const_methods_work_in_const_contexts() {
    assert_eq!((OPTIONS.enabled, OPTIONS.limit), (true, Some(9)));
}

trait Identified {
    fn id(&self) -> u8;
}

struct NonClone(u8);

impl Identified for NonClone {
    fn id(&self) -> u8 {
        self.0
    }
}

#[derive(With)]
struct GenericOptions<'a, T, const N: usize>
where
    T: Identified,
{
    #[with]
    value: T,
    borrowed: &'a str,
    bytes: [u8; N],
}

#[test]
fn generic_with_methods_preserve_bounds_and_borrowed_state() {
    let local = String::from("local");
    let value = GenericOptions {
        value: NonClone(1),
        borrowed: &local,
        bytes: [3; 4],
    }
    .with_value(NonClone(2));
    assert_eq!(value.value.id(), 2);
    assert_eq!(value.borrowed, "local");
    assert_eq!(value.bytes, [3; 4]);
}

#[derive(With)]
struct RawNames {
    #[with(name = r#type)]
    kind: u8,
    #[with]
    r#match: bool,
}

#[test]
fn raw_identifiers_work_in_explicit_and_conventional_names() {
    let value = RawNames {
        kind: 1,
        r#match: false,
    }
    .r#type(2)
    .with_match(true);
    assert_eq!(value.kind, 2);
    assert!(value.r#match);
}

mod parameter_names {
    #![allow(non_upper_case_globals)]

    use ergonomics::With;

    #[derive(With)]
    struct ConstNamedValue<const value: usize> {
        #[with]
        bytes: [u8; value],
    }

    #[test]
    fn generated_parameter_does_not_shadow_a_const_generic() {
        let value = ConstNamedValue { bytes: [0; 3] }.with_bytes([1; 3]);
        assert_eq!(value.bytes, [1; 3]);
    }
}

#[derive(Builder, With)]
struct SearchRequest {
    #[builder(into)]
    query: String,
    #[builder(default = 25)]
    page_size: usize,
    cursor: Option<String>,
    #[builder(default)]
    #[with]
    include_archived: bool,
}

#[test]
fn builder_and_with_share_a_declaration_without_sharing_policies() {
    let value = SearchRequest::builder()
        .query("rust async")
        .maybe_cursor(None)
        .build()
        .with_include_archived(true);
    assert_eq!(value.query, "rust async");
    assert_eq!(value.page_size, 25);
    assert!(value.cursor.is_none());
    assert!(value.include_archived);
}
