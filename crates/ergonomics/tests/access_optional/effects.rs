use core::cell::Cell;
use core::ops::Deref;

use ergonomics::Access;

struct Observed<'a> {
    value: String,
    dereferences: &'a Cell<usize>,
    drops: &'a Cell<usize>,
}

impl Deref for Observed<'_> {
    type Target = str;

    fn deref(&self) -> &str {
        self.dereferences.set(self.dereferences.get() + 1);
        self.value.as_str()
    }
}

impl Drop for Observed<'_> {
    fn drop(&mut self) {
        self.drops.set(self.drops.get() + 1);
    }
}

#[derive(Access)]
struct Borrowed<'a> {
    #[get(option_ref)]
    #[into]
    value: Option<Observed<'a>>,
}

#[derive(Access)]
struct Viewed<'a> {
    #[get(option_deref)]
    #[into]
    value: Option<Observed<'a>>,
}

#[test]
fn option_ref_calls_no_user_traits_and_preserves_owned_storage() {
    let dereferences = Cell::new(0);
    let drops = Cell::new(0);
    let record = Borrowed {
        value: Some(Observed {
            value: String::from("worker"),
            dereferences: &dereferences,
            drops: &drops,
        }),
    };
    let value = record.value().unwrap();
    let pointer = value.value.as_ptr();
    assert!(core::ptr::eq(value, record.value.as_ref().unwrap()));
    assert_eq!(dereferences.get(), 0);
    assert_eq!(drops.get(), 0);

    let owned = record.into_value().unwrap();
    assert_eq!(owned.value.as_ptr(), pointer);
    assert_eq!(dereferences.get(), 0);
    assert_eq!(drops.get(), 0);
    drop(owned);
    assert_eq!(drops.get(), 1);
}

#[test]
fn option_deref_calls_deref_exactly_once_for_each_some_view() {
    let dereferences = Cell::new(0);
    let drops = Cell::new(0);
    let record = Viewed {
        value: Some(Observed {
            value: String::from("worker"),
            dereferences: &dereferences,
            drops: &drops,
        }),
    };
    let pointer = record.value.as_ref().unwrap().value.as_ptr();
    assert_eq!(record.value().unwrap().as_ptr(), pointer);
    assert_eq!(dereferences.get(), 1);
    assert_eq!(record.value(), Some("worker"));
    assert_eq!(dereferences.get(), 2);
    assert_eq!(drops.get(), 0);

    let owned = record.into_value().unwrap();
    assert_eq!(owned.value.as_ptr(), pointer);
    assert_eq!(dereferences.get(), 2);
    drop(owned);
    assert_eq!(drops.get(), 1);
}

#[test]
fn none_never_invokes_deref_or_creates_payloads() {
    let dereferences = Cell::new(0);
    let drops = Cell::new(0);
    let mut absent = Viewed {
        value: Some(Observed {
            value: String::from("retained"),
            dereferences: &dereferences,
            drops: &drops,
        }),
    };
    let retained = absent.value.take();
    assert!(absent.value().is_none());
    assert!(absent.into_value().is_none());
    let absent: Borrowed<'_> = Borrowed { value: None };
    assert!(absent.value().is_none());
    assert!(absent.into_value().is_none());
    assert_eq!(dereferences.get(), 0);
    assert_eq!(drops.get(), 0);
    drop(retained);
    assert_eq!(drops.get(), 1);
}
