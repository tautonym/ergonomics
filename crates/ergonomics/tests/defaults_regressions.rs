#![deny(warnings)]
#![forbid(unsafe_code)]

use core::marker::PhantomData;
use std::sync::Mutex;

static INITIALIZATION_LOG: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());

struct Recorded {
    drop_event: &'static str,
}

impl Drop for Recorded {
    fn drop(&mut self) {
        INITIALIZATION_LOG.lock().unwrap().push(self.drop_event);
    }
}

fn record(create_event: &'static str, drop_event: &'static str) -> Recorded {
    INITIALIZATION_LOG.lock().unwrap().push(create_event);
    Recorded { drop_event }
}

fn exit_requested() -> bool {
    true
}

#[derive(ergonomics::Default)]
struct EarlyExit {
    #[default(record("created-first", "dropped-first"))]
    first: Recorded,
    #[default({
        if exit_requested() {
            INITIALIZATION_LOG.lock().unwrap().push("returned-early");
            return Self {
                first: Recorded { drop_event: "dropped-returned-first" },
                value: 99,
                last: Recorded { drop_event: "dropped-returned-last" },
            };
        }
        7
    })]
    value: u8,
    #[default(record("created-last", "dropped-last"))]
    last: Recorded,
}

#[test]
fn explicit_return_targets_the_owner_method_and_cleans_up_reached_fields() {
    INITIALIZATION_LOG.lock().unwrap().clear();
    let value = EarlyExit::default();
    assert_eq!(value.value, 99);
    assert_eq!(value.first.drop_event, "dropped-returned-first");
    assert_eq!(value.last.drop_event, "dropped-returned-last");
    assert_eq!(
        *INITIALIZATION_LOG.lock().unwrap(),
        ["created-first", "returned-early", "dropped-first"]
    );

    drop(value);
    assert_eq!(
        *INITIALIZATION_LOG.lock().unwrap(),
        [
            "created-first",
            "returned-early",
            "dropped-first",
            "dropped-returned-first",
            "dropped-returned-last",
        ]
    );
}

trait Create {
    fn create() -> Self
    where
        Self: Sized;

    fn number(&self) -> u16;
}

// This value intentionally has no Default implementation.
struct Created(u16);

impl Create for Created {
    fn create() -> Self {
        Self(73)
    }

    fn number(&self) -> u16 {
        self.0
    }
}

#[derive(ergonomics::Default)]
#[default(bound())]
struct Tail<T: Create + ?Sized>(#[default(T::create())] T);

fn default_tail<T: Create>() -> Tail<T> {
    Tail::default()
}

// This trait is referenced only by the authored bound override. Generated
// Default must keep that reference live for Rust's dead-code analysis.
trait OverrideDefault: Default {}

impl OverrideDefault for u8 {}

#[derive(ergonomics::Default)]
#[default(bound(T: OverrideDefault))]
struct Overridden<T>(T);

#[derive(ergonomics::Default)]
struct InferredTail<T: ?Sized>(T);

#[test]
fn overrides_retain_construction_requirements_and_keep_authored_bounds_live() {
    let value = default_tail::<Created>();
    assert_eq!(value.0.number(), 73);

    // The declaration itself still admits an unsized tail. Only construction
    // through Default is conditional on the selected field being Sized.
    let erased: &Tail<dyn Create> = &value;
    assert_eq!(erased.0.number(), 73);

    assert_eq!(Overridden::<u8>::default().0, 0);

    let bytes = InferredTail::<[u8; 2]>::default();
    let slice: &InferredTail<[u8]> = &bytes;
    assert_eq!(&slice.0, &[0, 0]);
}

macro_rules! owner_start_code {
    () => {
        Self::START_CODE
    };
}

struct NoDefault;

#[derive(ergonomics::Default)]
#[non_exhaustive]
enum State<T> {
    #[default]
    #[non_exhaustive]
    Ready {
        #[default(owner_start_code!())]
        code: u16,
        #[default({
            struct Local(u16);
            impl Local {
                fn make() -> Self {
                    Self(11)
                }
            }
            Local::make().0
        })]
        local: u16,
        marker: PhantomData<T>,
    },
    Other(T),
}

impl<T> State<T> {
    const START_CODE: u16 = 29;
}

#[test]
fn non_exhaustive_payload_defaults_keep_owner_and_nested_self_scopes() {
    let value = State::<NoDefault>::default();
    match value {
        State::Ready {
            code,
            local,
            marker,
        } => {
            assert_eq!(code, 29);
            assert_eq!(local, 11);
            assert_eq!(marker, PhantomData);
        }
        State::Other(_) => panic!("the explicitly selected variant must be constructed"),
    }
    assert!(matches!(State::Other(NoDefault), State::Other(_)));
}
