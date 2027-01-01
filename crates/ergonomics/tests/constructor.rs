use std::ops::RangeInclusive;
use std::sync::atomic::{AtomicUsize, Ordering};

static CONSTRUCTOR_CALLS: AtomicUsize = AtomicUsize::new(0);
static MINIMUM_DEFAULT_CALLS: AtomicUsize = AtomicUsize::new(0);

fn default_minimum() -> u32 {
    MINIMUM_DEFAULT_CALLS.fetch_add(1, Ordering::SeqCst);
    1
}

#[derive(Debug, PartialEq, Eq)]
enum LimitsError {
    Reversed { minimum: u32, maximum: u32 },
}

#[derive(Debug)]
struct Limits {
    // These representation fields deliberately differ from constructor inputs.
    range: RangeInclusive<u32>,
    label: Option<String>,
}

#[ergonomics::builder]
impl Limits {
    #[builder]
    fn new(
        #[builder(default = default_minimum())] minimum: u32,
        maximum: u32,
        #[builder(into)] label: Option<String>,
    ) -> Result<Self, LimitsError> {
        CONSTRUCTOR_CALLS.fetch_add(1, Ordering::SeqCst);
        if minimum > maximum {
            return Err(LimitsError::Reversed { minimum, maximum });
        }
        Ok(Self {
            range: minimum..=maximum,
            label,
        })
    }

    fn contains(&self, value: u32) -> bool {
        self.range.contains(&value)
    }
}

#[test]
fn constructor_backed_finishing_preserves_validation_return_type_and_original_api() {
    CONSTRUCTOR_CALLS.store(0, Ordering::SeqCst);
    MINIMUM_DEFAULT_CALLS.store(0, Ordering::SeqCst);

    // Creating and dropping a builder invokes neither defaults nor validation.
    let unfinished = Limits::builder().maximum(8);
    assert_eq!(CONSTRUCTOR_CALLS.load(Ordering::SeqCst), 0);
    assert_eq!(MINIMUM_DEFAULT_CALLS.load(Ordering::SeqCst), 0);
    drop(unfinished);
    assert_eq!(CONSTRUCTOR_CALLS.load(Ordering::SeqCst), 0);
    assert_eq!(MINIMUM_DEFAULT_CALLS.load(Ordering::SeqCst), 0);

    let result: Result<Limits, LimitsError> = Limits::builder().maximum(5).label("window").build();
    let value = result.expect("valid limits");
    assert_eq!(value.range, 1..=5);
    assert_eq!(value.label.as_deref(), Some("window"));
    assert!(value.contains(3));
    assert!(!value.contains(6));
    assert_eq!(CONSTRUCTOR_CALLS.load(Ordering::SeqCst), 1);
    assert_eq!(MINIMUM_DEFAULT_CALLS.load(Ordering::SeqCst), 1);

    let error = Limits::builder()
        .minimum(9)
        .maximum(4)
        .build()
        .expect_err("constructor must reject reversed range");
    assert_eq!(
        error,
        LimitsError::Reversed {
            minimum: 9,
            maximum: 4,
        }
    );
    assert_eq!(CONSTRUCTOR_CALLS.load(Ordering::SeqCst), 2);
    assert_eq!(MINIMUM_DEFAULT_CALLS.load(Ordering::SeqCst), 1);

    // The original constructor keeps its ordinary positional signature.
    let direct = Limits::new(2, 4, Some(String::from("direct"))).expect("direct constructor");
    assert_eq!(direct.range, 2..=4);
    assert_eq!(direct.label.as_deref(), Some("direct"));
    assert_eq!(CONSTRUCTOR_CALLS.load(Ordering::SeqCst), 3);
    assert_eq!(MINIMUM_DEFAULT_CALLS.load(Ordering::SeqCst), 1);

    let explicit_none = Limits::builder()
        .maximum(8)
        .minimum(3)
        .maybe_label(None)
        .build()
        .expect("explicit optional input");
    assert_eq!(explicit_none.range, 3..=8);
    assert!(explicit_none.label.is_none());
    assert_eq!(CONSTRUCTOR_CALLS.load(Ordering::SeqCst), 4);
    assert_eq!(MINIMUM_DEFAULT_CALLS.load(Ordering::SeqCst), 1);
}

struct Encoded {
    bytes: Vec<u8>,
}

#[ergonomics::builder]
impl Encoded {
    #[builder]
    fn from_text(#[builder(into)] text: String) -> Self {
        Self {
            bytes: text.into_bytes(),
        }
    }
}

#[test]
fn an_infallible_constructor_returns_the_value_directly() {
    let value: Encoded = Encoded::builder().text("owned bytes").build();
    assert_eq!(value.bytes, b"owned bytes");

    let direct = Encoded::from_text(String::from("direct"));
    assert_eq!(direct.bytes, b"direct");
}
