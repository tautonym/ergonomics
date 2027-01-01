use super::NoDefault;
use std::time::Duration;

#[derive(ergonomics::Default)]
enum Policy<T> {
    Supplied(T),
    #[default]
    Backoff {
        #[default(3)]
        attempts: u8,
        #[default(Duration::from_millis(100))]
        delay: Duration,
        label: String,
    },
}

#[test]
fn a_selected_named_variant_defaults_only_its_payload() {
    match Policy::<NoDefault>::default() {
        Policy::Backoff {
            attempts,
            delay,
            label,
        } => {
            assert_eq!(attempts, 3);
            assert_eq!(delay, Duration::from_millis(100));
            assert!(label.is_empty());
        }
        Policy::Supplied(_) => panic!("the selected variant must be used"),
    }
    match Policy::Supplied(NoDefault(5)) {
        Policy::Supplied(value) => assert_eq!(value.0, 5),
        Policy::Backoff { .. } => panic!("ordinary enum construction is retained"),
    }
}

#[derive(ergonomics::Default)]
enum TuplePolicy<T> {
    Supplied(T),
    #[default]
    Ready(#[default(11)] u16, String),
}

#[derive(ergonomics::Default)]
enum UnitPolicy<T> {
    #[default]
    Ready,
    Supplied(T),
}

#[derive(ergonomics::Default)]
enum EmptyTuplePolicy {
    #[default]
    Ready(),
}

#[derive(ergonomics::Default)]
enum EmptyNamedPolicy {
    #[default]
    Ready {},
}

#[test]
fn tuple_unit_and_empty_selected_variants_keep_their_shapes() {
    match TuplePolicy::<NoDefault>::default() {
        TuplePolicy::Ready(number, text) => {
            assert_eq!(number, 11);
            assert!(text.is_empty());
        }
        TuplePolicy::Supplied(_) => panic!("wrong default variant"),
    }
    let TuplePolicy::Supplied(value) = TuplePolicy::Supplied(NoDefault(8)) else {
        panic!("ordinary tuple variant")
    };
    assert_eq!(value.0, 8);
    assert!(matches!(
        UnitPolicy::<NoDefault>::default(),
        UnitPolicy::Ready
    ));
    let UnitPolicy::Supplied(value) = UnitPolicy::Supplied(NoDefault(4)) else {
        panic!("ordinary payload variant")
    };
    assert_eq!(value.0, 4);
    let EmptyTuplePolicy::Ready() = EmptyTuplePolicy::default();
    let EmptyNamedPolicy::Ready {} = EmptyNamedPolicy::default();
}

struct Explosive;

impl Default for Explosive {
    fn default() -> Self {
        panic!("the unselected payload must never be initialized")
    }
}

#[derive(ergonomics::Default)]
enum SelectedOnly {
    Dangerous(Explosive),
    #[default]
    Ready,
}

#[test]
fn unselected_payload_defaults_are_not_evaluated() {
    assert!(matches!(SelectedOnly::default(), SelectedOnly::Ready));
    assert!(matches!(
        SelectedOnly::Dangerous(Explosive),
        SelectedOnly::Dangerous(_)
    ));
}
