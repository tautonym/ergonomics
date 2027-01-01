use std::sync::Arc;

struct Component(u8);

trait NativeValue {
    fn value(&self) -> u8;
}

impl NativeValue for Component {
    fn value(&self) -> u8 {
        99
    }
}

impl Component {
    fn value(&self) -> u8 {
        self.0
    }

    fn r#type(&self) -> u8 {
        self.0 + 1
    }
}

trait View {
    fn value(&self) -> u8;
    fn native(&self) -> u8;
}

struct Handle {
    inner: Arc<Component>,
}

#[ergonomics::delegate(to = inner)]
impl View for Handle {
    fn value(&self) -> u8;
    fn native(&self) -> u8 {
        NativeValue::value(self.inner.as_ref())
    }
}

#[test]
fn ordinary_lookup_preserves_inherent_method_precedence() {
    let handle = Handle {
        inner: Arc::new(Component(4)),
    };
    assert_eq!(View::value(&handle), 4);
    assert_eq!(handle.native(), 99);
}

trait Read {
    fn read(&self) -> u8;
}

struct Nested<T> {
    inner: (T,),
}

#[ergonomics::delegate(to = inner.0)]
impl Read for Nested<Box<Component>> {
    #[delegate(method = r#type)]
    fn read(&self) -> u8;
}

#[ergonomics::delegate(to = inner.0)]
impl Read for Nested<&Component> {
    #[delegate(method = value)]
    fn read(&self) -> u8;
}

#[test]
fn nested_tuple_targets_keep_box_autodereference_and_raw_aliases() {
    let handle = Nested {
        inner: (Box::new(Component(8)),),
    };
    assert_eq!(handle.read(), 9);
}

#[test]
fn reference_components_use_normal_borrow_and_method_lookup() {
    let component = Component(17);
    let handle = Nested {
        inner: (&component,),
    };
    assert_eq!(handle.read(), 17);
}

mod imported {
    pub(super) struct Component;
    pub(super) trait Imported {
        fn value(&self) -> u8;
    }
    impl Imported for Component {
        fn value(&self) -> u8 {
            29
        }
    }
}

use imported::Imported;

struct ImportedHandle(imported::Component);

#[ergonomics::delegate(to = 0)]
impl Read for ImportedHandle {
    #[delegate(method = value)]
    fn read(&self) -> u8;
}

#[test]
fn imported_component_traits_participate_in_normal_lookup() {
    assert_eq!(ImportedHandle(imported::Component).read(), 29);
}
