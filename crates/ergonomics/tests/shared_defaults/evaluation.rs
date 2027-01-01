use std::cell::RefCell;

thread_local! {
    static EVENTS: RefCell<Vec<(&'static str, &'static str)>> = const { RefCell::new(Vec::new()) };
}

fn record(kind: &'static str, name: &'static str) {
    EVENTS.with(|events| events.borrow_mut().push((kind, name)));
}

fn reset() {
    EVENTS.with(|events| events.borrow_mut().clear());
}

fn events() -> Vec<(&'static str, &'static str)> {
    EVENTS.with(|events| events.borrow().clone())
}

struct Token(&'static str);

impl Drop for Token {
    fn drop(&mut self) {
        record("drop", self.0);
    }
}

fn make(name: &'static str) -> Token {
    record("make", name);
    Token(name)
}

struct Input(&'static str);

impl From<Input> for Token {
    fn from(value: Input) -> Self {
        record("convert", value.0);
        Self(value.0)
    }
}

#[derive(ergonomics::Default, ergonomics::Builder)]
#[default(builder)]
struct Policy {
    #[builder(default = make("first"), into)]
    first: Token,
    #[builder(default = make("second"))]
    second: Token,
}

#[test]
fn each_default_call_evaluates_the_policies_once_in_declaration_order() {
    reset();
    let direct = Policy::default();
    assert_eq!(events(), [("make", "first"), ("make", "second")]);
    assert_eq!((direct.first.0, direct.second.0), ("first", "second"));
    drop(direct);
    reset();
    let another = Policy::default();
    assert_eq!(events(), [("make", "first"), ("make", "second")]);
    drop(another);
}

#[test]
fn builder_defaults_stay_lazy_and_supplied_inputs_suppress_them() {
    reset();
    let builder = Policy::builder().first(Input("custom"));
    assert_eq!(events(), [("convert", "custom")]);
    let built = builder.build();
    assert_eq!(events(), [("convert", "custom"), ("make", "second")]);
    assert_eq!((built.first.0, built.second.0), ("custom", "second"));
    drop(built);
    assert_eq!(
        events(),
        [
            ("convert", "custom"),
            ("make", "second"),
            ("drop", "custom"),
            ("drop", "second"),
        ]
    );
}

#[test]
fn abandoning_a_builder_only_drops_values_that_were_supplied() {
    reset();
    let builder = Policy::builder().second(Token("supplied"));
    assert!(events().is_empty());
    drop(builder);
    assert_eq!(events(), [("drop", "supplied")]);
}

fn fail() -> Token {
    record("make", "failure");
    panic!("authored failure")
}

#[derive(ergonomics::Default, ergonomics::Builder)]
#[default(builder)]
struct Panicking {
    #[builder(default = make("first"))]
    first: Token,
    #[builder(default = fail())]
    second: Token,
    #[builder(default = make("unreached"))]
    third: Token,
}

#[test]
fn panics_drop_initialized_fields_and_skip_later_policies() {
    reset();
    assert!(std::panic::catch_unwind(Panicking::default).is_err());
    assert_eq!(
        events(),
        [("make", "first"), ("make", "failure"), ("drop", "first")]
    );
    reset();
    assert!(std::panic::catch_unwind(|| Panicking::builder().build()).is_err());
    assert_eq!(
        events(),
        [("make", "first"), ("make", "failure"), ("drop", "first")]
    );
    let supplied = Panicking::builder()
        .first(Token("one"))
        .second(Token("two"))
        .third(Token("three"))
        .build();
    assert_eq!(supplied.first.0, "one");
    assert_eq!(supplied.second.0, "two");
    assert_eq!(supplied.third.0, "three");
}

fn should_return() -> bool {
    true
}

fn later() -> u8 {
    record("make", "later");
    29
}

#[derive(ergonomics::Default, ergonomics::Builder)]
#[default(builder)]
struct MixedFlow {
    #[default({ if should_return() { return Self { first: 11, second: 13 }; } 17 })]
    first: u8,
    #[builder(default = later())]
    second: u8,
}

#[test]
fn an_unshared_default_expression_keeps_its_owner_return_scope() {
    reset();
    let direct = MixedFlow::default();
    assert_eq!((direct.first, direct.second), (11, 13));
    assert!(events().is_empty());
    let built = MixedFlow::builder().first(19).build();
    assert_eq!((built.first, built.second), (19, 29));
    assert_eq!(events(), [("make", "later")]);
}
