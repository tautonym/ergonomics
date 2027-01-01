use std::rc::Rc;

struct Counter(u16);
impl Counter {
    const fn r#type(&self) -> u16 {
        self.0
    }
    fn advance(&mut self, count: u16) {
        self.0 += count;
    }
}
struct Nested {
    r#type: (Counter,),
}
struct Handle {
    inner: (Nested,),
}

#[ergonomics::delegate(to = inner.0.r#type.0)]
impl Handle {
    #[delegate(method = r#type)]
    pub const fn value(&self) -> u16;
    pub fn advance(&mut self, count: u16);
    pub const FACTOR: u16 = 2;
    pub fn doubled(&self) -> u16 {
        self.value() * Self::FACTOR
    }
}

const VALUE: u16 = Handle {
    inner: (Nested {
        r#type: (Counter(7),),
    },),
}
.value();

#[test]
fn nested_tuple_raw_paths_and_const_methods_retain_authored_bodies() {
    let mut value = Handle {
        inner: (Nested {
            r#type: (Counter(3),),
        },),
    };
    assert_eq!(VALUE, 7);
    value.advance(4);
    assert_eq!(value.doubled(), 14);
}

trait Description {
    fn description(&self) -> &'static str;
}
impl Description for Counter {
    fn description(&self) -> &'static str {
        "counter"
    }
}
struct Shared {
    inner: Rc<Counter>,
}
#[ergonomics::delegate(to = inner)]
impl Shared {
    fn description(&self) -> &'static str;
    #[delegate(method = r#type)]
    fn value(&self) -> u16;
}

#[test]
fn ordinary_autoderef_and_in_scope_trait_lookup_are_preserved() {
    let value = Shared {
        inner: Rc::new(Counter(4)),
    };
    assert_eq!(value.description(), "counter");
    assert_eq!(value.value(), 4);
}
