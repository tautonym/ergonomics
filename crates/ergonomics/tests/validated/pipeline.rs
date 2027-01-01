use std::cell::RefCell;
use std::rc::Rc;

type Trace = Rc<RefCell<Vec<&'static str>>>;

struct Input {
    number: i32,
    trace: Trace,
}

struct Source(Input);

impl From<Source> for Input {
    fn from(source: Source) -> Self {
        source.0.trace.borrow_mut().push("into");
        source.0
    }
}

fn add(mut value: Input) -> Input {
    value.trace.borrow_mut().push("add");
    value.number += 2;
    value
}

fn multiply(mut value: Input) -> Input {
    value.trace.borrow_mut().push("multiply");
    value.number *= 3;
    value
}

fn positive(value: &Input) -> Result<(), &'static str> {
    value.trace.borrow_mut().push("positive");
    if value.number > 0 {
        Ok(())
    } else {
        Err("positive")
    }
}

fn below_ten(value: &Input) -> Result<(), &'static str> {
    value.trace.borrow_mut().push("below_ten");
    if value.number < 10 {
        Ok(())
    } else {
        Err("below_ten")
    }
}

#[derive(ergonomics::Validated, ergonomics::Value)]
#[validated(
    validate(positive, below_ten),
    error = &'static str,
    into,
    normalize(add, multiply),
)]
#[value(into_inner)]
struct Number(Input);

fn input(number: i32) -> (Input, Trace) {
    let trace = Rc::new(RefCell::new(Vec::new()));
    let value = Input {
        number,
        trace: Rc::clone(&trace),
    };
    (value, trace)
}

#[test]
fn conversion_precedes_ordered_normalization_then_validation() {
    let (value, trace) = input(1);
    let result = Number::new(Source(value)).unwrap().into_inner();
    assert_eq!(result.number, 9);
    assert_eq!(
        *trace.borrow(),
        ["into", "add", "multiply", "positive", "below_ten"]
    );
}

#[test]
fn first_validation_error_stops_later_checks() {
    let (value, trace) = input(-3);
    let rejection = Number::new(value).err().unwrap();
    assert_eq!(rejection.value().number, -3);
    assert_eq!(*rejection.error(), "positive");
    assert_eq!(*trace.borrow(), ["add", "multiply", "positive"]);
}

#[test]
fn later_error_retains_normalized_candidate() {
    let (value, trace) = input(2);
    let rejection = Number::new(value).err().unwrap();
    assert_eq!(*rejection.error(), "below_ten");
    let (value, error) = rejection.into_parts();
    assert_eq!(value.number, 12);
    assert_eq!(error, "below_ten");
    assert_eq!(
        *trace.borrow(),
        ["add", "multiply", "positive", "below_ten"]
    );
}

#[derive(ergonomics::Validated, ergonomics::Value)]
#[validated(validate(positive), error = &'static str)]
#[value(into_inner)]
struct Exact {
    inner: Input,
}

#[test]
fn omitted_normalization_checks_and_preserves_exact_input() {
    let (value, trace) = input(7);
    assert_eq!(Exact::new(value).unwrap().into_inner().number, 7);
    assert_eq!(*trace.borrow(), ["positive"]);
}

#[derive(ergonomics::Validated, ergonomics::Value)]
#[validated(normalize(add, add), validate(positive, positive), error = &'static str)]
#[value(into_inner)]
struct Repeated(Input);

#[test]
fn repeated_paths_run_once_per_explicit_occurrence() {
    let (value, trace) = input(0);
    assert_eq!(Repeated::new(value).unwrap().into_inner().number, 4);
    assert_eq!(*trace.borrow(), ["add", "add", "positive", "positive"]);
}
