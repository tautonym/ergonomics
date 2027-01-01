use std::cell::Cell;
use std::marker::PhantomPinned;
use std::pin::Pin;

struct Text(String);
impl Text {
    fn view(self: Pin<&Self>) -> &str {
        self.get_ref().0.as_str()
    }
}

struct Handle {
    inner: Pin<Box<Text>>,
    projects: Cell<usize>,
    _pin: PhantomPinned,
}

impl Handle {
    fn project(self: Pin<&Self>) -> Pin<&Text> {
        self.projects.set(self.projects.get() + 1);
        self.get_ref().inner.as_ref()
    }
}

#[ergonomics::delegate(to = unused)]
impl Handle {
    #[delegate(project = Self::project)]
    fn view<'a>(self: Pin<&'a Self>) -> &'a str;
}

#[test]
fn shared_projection_supports_a_pinned_owner_and_preserves_named_borrows() {
    let owner = Box::pin(Handle {
        inner: Box::pin(Text(String::from("events"))),
        projects: Cell::new(0),
        _pin: PhantomPinned,
    });
    let expected = owner.inner.0.as_ptr();
    let first = owner.as_ref().view();
    let second = owner.as_ref().view();
    assert_eq!((first, second), ("events", "events"));
    assert_eq!(first.as_ptr(), expected);
    assert_eq!(owner.projects.get(), 2);
}

struct Byte(u8);
impl Byte {
    const fn value(self: Pin<&Self>) -> u8 {
        self.get_ref().0
    }
}
struct ConstHandle(Byte);
impl ConstHandle {
    const fn project(self: Pin<&Self>) -> Pin<&Byte> {
        Pin::new(&self.get_ref().0)
    }
}
#[ergonomics::delegate(to = 0)]
impl ConstHandle {
    #[delegate(project = Self::project)]
    const fn value(self: Pin<&Self>) -> u8;
}

#[test]
fn const_shared_projection_remains_a_const_call() {
    const VALUE: u8 = Pin::new(&ConstHandle(Byte(17))).value();
    assert_eq!(VALUE, 17);
}
