use ergonomics::Value;
use std::sync::atomic::{AtomicUsize, Ordering};

struct InputEvidence {
    address: *const u8,
    length: usize,
}

struct ParseRejection(InputEvidence);

static PARSE_CALLS: AtomicUsize = AtomicUsize::new(0);

#[derive(Value)]
#[value(from_str = inspect_text, error = ParseRejection, as_ref, into_inner)]
struct Parsed(InputEvidence);

fn inspect_text(text: &str) -> Result<Parsed, ParseRejection> {
    PARSE_CALLS.fetch_add(1, Ordering::Relaxed);
    let evidence = InputEvidence {
        address: text.as_ptr(),
        length: text.len(),
    };
    if text.is_empty() {
        Err(ParseRejection(evidence))
    } else {
        Ok(Parsed(evidence))
    }
}

#[test]
fn parsing_calls_the_selected_function_with_the_original_str_and_returns_its_result() {
    PARSE_CALLS.store(0, Ordering::Relaxed);
    let text = String::from("audit.events");
    let value = text.parse::<Parsed>().ok().expect("nonempty text");
    assert_eq!(value.as_ref().address, text.as_ptr());
    assert_eq!(value.as_ref().length, text.len());
    assert_eq!(PARSE_CALLS.load(Ordering::Relaxed), 1);
    let evidence = value.into_inner();
    assert_eq!(evidence.address, text.as_ptr());

    let empty = String::new();
    let error = empty.parse::<Parsed>().err().expect("empty text");
    assert_eq!(error.0.address, empty.as_ptr());
    assert_eq!(error.0.length, 0);
    assert_eq!(PARSE_CALLS.load(Ordering::Relaxed), 2);
}

#[derive(Value)]
#[value(try_from = make_port, error = u16, as_ref)]
struct Port(u16);

fn make_port(value: u16) -> Result<Port, u16> {
    if value == 0 {
        Err(value)
    } else {
        Ok(Port(value))
    }
}

#[test]
fn a_free_function_can_own_checked_construction() {
    let value = Port::try_from(8080).expect("valid port");
    assert_eq!(*value.as_ref(), 8080);
    assert_eq!(Port::try_from(0).err(), Some(0));
}

trait ParseValue: Sized {
    fn parse(value: &str) -> Result<Self, usize>;
}

#[derive(Value)]
#[value(from_str = <Self as ParseValue>::parse, error = usize, as_ref)]
struct CharacterCount(usize);

impl ParseValue for CharacterCount {
    fn parse(value: &str) -> Result<Self, usize> {
        if value.is_empty() {
            Err(0)
        } else {
            Ok(Self(value.chars().count()))
        }
    }
}

#[test]
fn qualified_function_paths_work_for_selected_parsing() {
    let value = "🦀a".parse::<CharacterCount>().expect("two characters");
    assert_eq!(*value.as_ref(), 2);
    assert_eq!("".parse::<CharacterCount>().err(), Some(0));
}

#[derive(Value)]
#[value(from, from_str = Self::parse_nonzero, error = (), as_ref)]
struct ParsedNonzero(u8);

impl ParsedNonzero {
    fn parse_nonzero(text: &str) -> Result<Self, ()> {
        match text.parse::<u8>() {
            Ok(value) if value > 0 => Ok(Self(value)),
            _ => Err(()),
        }
    }
}

#[test]
fn explicit_raw_construction_and_parsing_remain_independent_policies() {
    assert_eq!(*ParsedNonzero::from(0).as_ref(), 0);
    assert!("0".parse::<ParsedNonzero>().is_err());
    assert_eq!(*"2".parse::<ParsedNonzero>().unwrap().as_ref(), 2);
}
