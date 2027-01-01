use std::cell::Cell;
use std::rc::Rc;

struct Measured(usize);

#[ergonomics::builder]
impl Measured {
    #[builder]
    fn new<T: AsRef<str>>(#[builder(default)] value: T) -> Self {
        Self(value.as_ref().len())
    }
}

#[test]
fn supplying_a_method_generic_value_does_not_require_default() {
    struct NotDefault(&'static str);
    impl AsRef<str> for NotDefault {
        fn as_ref(&self) -> &str {
            self.0
        }
    }
    let supplied = Measured::builder().value(NotDefault("supplied")).build();
    let omitted = Measured::builder::<String>().build();
    assert_eq!((supplied.0, omitted.0), (8, 0));
}

trait Policy {
    const VALUE: usize;
}

struct Preferred;
impl Policy for Preferred {
    const VALUE: usize = 17;
}

struct Configured(usize);

#[ergonomics::builder]
impl Configured {
    #[builder]
    fn new<P: Policy>(#[builder(default = P::VALUE)] value: usize) -> Self {
        Self(value)
    }
}

#[test]
fn a_generic_used_only_by_a_default_reaches_both_finish_states() {
    assert_eq!(Configured::builder::<Preferred>().build().0, 17);
    assert_eq!(Configured::builder::<Preferred>().value(4).build().0, 4);
}

struct Choice(Option<usize>);

#[ergonomics::builder]
impl Choice {
    #[builder]
    fn new<T: Into<usize>>(#[builder(required)] value: Option<T>) -> Self {
        Self(value.map(Into::into))
    }
}

#[test]
fn required_generic_options_accept_explicit_none_and_some() {
    assert_eq!(Choice::builder::<u8>().value(None).build().0, None);
    assert_eq!(Choice::builder().value(Some(9_u8)).build().0, Some(9));
}

struct Source {
    value: usize,
    events: Rc<Cell<usize>>,
}
struct Converted(Source);

impl From<Source> for Converted {
    fn from(value: Source) -> Self {
        value.events.set(value.events.get() + 1);
        Self(value)
    }
}

impl From<Converted> for usize {
    fn from(value: Converted) -> Self {
        value.0.events.set(value.0.events.get() + 10);
        value.0.value
    }
}

struct Count(usize);

#[ergonomics::builder]
impl Count {
    #[builder]
    fn new<T: Into<usize>>(#[builder(into)] value: T) -> Self {
        Self(value.into())
    }
}

#[test]
fn setter_conversion_and_constructor_conversion_run_at_their_authored_times() {
    let events = Rc::new(Cell::new(0));
    let pending = Count::builder::<Converted>().value(Source {
        value: 12,
        events: Rc::clone(&events),
    });
    assert_eq!(events.get(), 1);
    let count = pending.build();
    assert_eq!(events.get(), 11);
    assert_eq!(count.0, 12);
}

struct Deferred(usize);

#[ergonomics::builder]
impl Deferred {
    #[builder]
    fn new<T: AsRef<usize>>(#[builder(default)] value: T) -> Self {
        Self(*value.as_ref())
    }
}

#[test]
fn omitted_non_send_method_input_does_not_make_the_pending_builder_non_send() {
    fn assert_send<T: Send>(_: &T) {}
    let pending = Deferred::builder::<Rc<usize>>();
    assert_send(&pending);
    assert_eq!(pending.build().0, 0);
    let supplied = Deferred::builder().value(Rc::new(8)).build();
    assert_eq!(supplied.0, 8);
}
