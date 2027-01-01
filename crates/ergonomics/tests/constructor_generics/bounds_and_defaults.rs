use std::cell::Cell;
use std::rc::Rc;

struct Cloned<T> {
    first: T,
    second: T,
}

#[ergonomics::builder]
impl<T> Cloned<T>
where
    T: AsRef<str>,
{
    #[builder]
    fn duplicate(value: T) -> Self
    where
        T: Clone,
    {
        Self {
            first: value.clone(),
            second: value,
        }
    }
}

struct CountedClone {
    value: Rc<String>,
    clones: Rc<Cell<usize>>,
}

impl Clone for CountedClone {
    fn clone(&self) -> Self {
        self.clones.set(self.clones.get() + 1);
        Self {
            value: Rc::clone(&self.value),
            clones: Rc::clone(&self.clones),
        }
    }
}

impl AsRef<str> for CountedClone {
    fn as_ref(&self) -> &str {
        self.value.as_str()
    }
}

#[test]
fn method_where_clauses_hold_and_only_the_constructor_clones() {
    let value = Rc::new(String::from("shared"));
    let clones = Rc::new(Cell::new(0));
    let pending = Cloned::builder().value(CountedClone {
        value: Rc::clone(&value),
        clones: Rc::clone(&clones),
    });
    assert_eq!(clones.get(), 0);

    let pair = pending.build();
    assert_eq!(clones.get(), 1);
    assert!(Rc::ptr_eq(&pair.first.value, &value));
    assert!(Rc::ptr_eq(&pair.second.value, &value));
    assert_eq!(pair.first.as_ref(), "shared");
}

struct Defaulted<T>(T);

#[ergonomics::builder]
impl<T> Defaulted<T> {
    #[builder]
    fn new(#[builder(default)] value: T) -> Self {
        Self(value)
    }
}

#[test]
fn generic_default_is_required_only_when_the_input_is_omitted() {
    struct NoDefault(u8);
    let explicit = Defaulted::builder().value(NoDefault(12)).build();
    let omitted = Defaulted::<u32>::builder().build();
    assert_eq!(explicit.0 .0, 12);
    assert_eq!(omitted.0, 0);
}

struct RequiredChoice<T>(Option<T>);

#[ergonomics::builder]
impl<T> RequiredChoice<T> {
    #[builder]
    fn new(#[builder(required)] choice: Option<T>) -> Self {
        Self(choice)
    }
}

#[test]
fn required_options_accept_an_explicit_none_or_owned_value() {
    let absent = RequiredChoice::<String>::builder().choice(None).build();
    assert!(absent.0.is_none());

    let owned = String::from("selected");
    let allocation = owned.as_ptr();
    let chosen = RequiredChoice::builder().choice(Some(owned)).build();
    let value = chosen.0.expect("explicit Some");
    assert_eq!(value.as_ptr(), allocation);
}
