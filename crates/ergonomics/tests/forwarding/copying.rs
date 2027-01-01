use std::cell::Cell;
use std::rc::Rc;

#[derive(Clone, Copy)]
struct Network {
    connect: u64,
    read: u64,
}

impl Network {
    fn connect(&self) -> u64 {
        self.connect + 100
    }
}

#[derive(Clone, Copy)]
struct Options {
    network: Network,
}

#[ergonomics::forward(fields = network, copy)]
impl Options {
    #[must_use]
    const fn connect(self) -> u64;

    const fn read(&self) -> u64;

    fn total(&self) -> u64 {
        self.connect() + self.read()
    }
}

const OPTIONS: Options = Options {
    network: Network {
        connect: 7,
        read: 13,
    },
};
const OBSERVED: (u64, u64) = (OPTIONS.connect(), OPTIONS.read());

#[test]
fn const_getters_preserve_exact_receiver_signatures() {
    let connect: fn(Options) -> u64 = Options::connect;
    let read: fn(&Options) -> u64 = Options::read;
    assert_eq!(OBSERVED, (7, 13));
    assert_eq!((connect(OPTIONS), read(&OPTIONS)), OBSERVED);
    assert_eq!(OPTIONS.total(), 20);
}

#[test]
fn a_field_is_selected_even_when_an_inner_method_has_the_same_name() {
    assert_eq!(OPTIONS.connect(), 7);
    assert_eq!(OPTIONS.network.connect(), 107);
}

#[derive(Copy)]
struct CopyWithoutCloning(u8);

// A deliberately observable Clone proves that copying does not call it.
#[allow(clippy::non_canonical_clone_impl)]
impl Clone for CopyWithoutCloning {
    fn clone(&self) -> Self {
        panic!("copy forwarding must not call Clone")
    }
}

struct Inner {
    value: CopyWithoutCloning,
}

struct Tracked {
    inner: Inner,
    drops: Rc<Cell<usize>>,
}

impl Drop for Tracked {
    fn drop(&mut self) {
        self.drops.set(self.drops.get() + 1);
    }
}

#[ergonomics::forward(fields = inner, copy)]
impl Tracked {
    fn value(&self) -> CopyWithoutCloning;
}

#[test]
fn copying_a_leaf_neither_clones_nor_drops_a_borrowed_owner() {
    let drops = Rc::new(Cell::new(0));
    let owner = Tracked {
        inner: Inner {
            value: CopyWithoutCloning(31),
        },
        drops: Rc::clone(&drops),
    };
    assert_eq!(owner.value().0, 31);
    assert_eq!(owner.value().0, 31);
    assert_eq!(drops.get(), 0);
    drop(owner);
    assert_eq!(drops.get(), 1);
}
