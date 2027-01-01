use std::cell::{Cell, RefCell};
use std::rc::Rc;

pub type Events = Rc<RefCell<Vec<&'static str>>>;

#[derive(Debug, PartialEq, Eq)]
pub struct Failure(pub u8);

pub struct Resource {
    pub name: &'static str,
    pub events: Events,
    pub reject: bool,
    pub panic: bool,
}

impl Resource {
    pub fn new(name: &'static str, events: &Events) -> Self {
        Self {
            name,
            events: events.clone(),
            reject: false,
            panic: false,
        }
    }
}

impl Drop for Resource {
    fn drop(&mut self) {
        self.events.borrow_mut().push(self.name);
    }
}

pub struct Input {
    pub candidate: Resource,
    pub converted: Rc<Cell<bool>>,
    pub panic: bool,
}

impl From<Input> for Resource {
    fn from(value: Input) -> Self {
        value.candidate.events.borrow_mut().push("convert");
        value.converted.set(true);
        assert!(!value.panic, "conversion panic");
        value.candidate
    }
}

#[derive(ergonomics::With)]
pub struct Owner {
    #[with(into, validate_with_owner = Self::check, error = Failure)]
    pub resource: Resource,
    pub retained: Resource,
    pub observed: Rc<Cell<&'static str>>,
    pub converted: Rc<Cell<bool>>,
    pub events: Events,
}

impl Owner {
    pub fn new(
        events: &Events,
        observed: &Rc<Cell<&'static str>>,
        converted: &Rc<Cell<bool>>,
    ) -> Self {
        Self {
            resource: Resource::new("old", events),
            retained: Resource::new("retained", events),
            observed: observed.clone(),
            converted: converted.clone(),
            events: events.clone(),
        }
    }

    fn check(&self, candidate: &Resource) -> Result<(), Failure> {
        assert!(
            self.converted.get(),
            "conversion must precede owner inspection"
        );
        assert_eq!(self.resource.name, "old");
        assert_eq!(self.retained.name, "retained");
        self.events.borrow_mut().push("validate");
        assert!(!candidate.panic, "validator panic");
        if candidate.reject {
            Err(Failure(7))
        } else {
            Ok(())
        }
    }
}

impl Drop for Owner {
    fn drop(&mut self) {
        self.observed.set(self.resource.name);
        self.events.borrow_mut().push("owner");
    }
}
