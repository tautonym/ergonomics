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

    fn check(&self) -> Result<(), Failure> {
        self.events.borrow_mut().push("validate");
        assert!(!self.panic, "validator panic");
        if self.reject {
            Err(Failure(7))
        } else {
            Ok(())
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
    pub panic: bool,
}

impl From<Input> for Resource {
    fn from(value: Input) -> Self {
        value.candidate.events.borrow_mut().push("convert");
        assert!(!value.panic, "conversion panic");
        value.candidate
    }
}

#[derive(ergonomics::With)]
pub struct Owner {
    #[with(into, validate = Resource::check, error = Failure)]
    pub resource: Resource,
    pub retained: Resource,
    pub observed: Rc<Cell<&'static str>>,
    pub events: Events,
}

impl Owner {
    pub fn new(events: &Events, observed: &Rc<Cell<&'static str>>) -> Self {
        Self {
            resource: Resource::new("old", events),
            retained: Resource::new("retained", events),
            observed: observed.clone(),
            events: events.clone(),
        }
    }
}

impl Drop for Owner {
    fn drop(&mut self) {
        self.observed.set(self.resource.name);
        self.events.borrow_mut().push("owner");
    }
}
