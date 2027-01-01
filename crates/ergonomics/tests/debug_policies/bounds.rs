use std::cell::Cell;
use std::fmt;
use std::ops::Deref;

pub struct Opaque(pub String);

fn label(value: &Opaque) -> &str {
    &value.0
}

#[derive(ergonomics::Debug)]
pub struct BorrowedView {
    #[debug(summary = label)]
    pub value: Opaque,
}

#[test]
fn a_summary_may_borrow_its_non_debug_non_clone_field() {
    let value = BorrowedView {
        value: Opaque("public label".into()),
    };
    assert_eq!(
        format!("{value:?}"),
        "BorrowedView { value: \"public label\" }"
    );
    assert!(core::ptr::eq(label(&value.value), value.value.0.as_str()));
}

fn size<T: ?Sized>(value: &T) -> usize {
    core::mem::size_of_val(value)
}

#[derive(ergonomics::Debug)]
pub struct SizedView<T: ?Sized>(#[debug(summary = size::<T>)] pub T);

#[derive(ergonomics::Debug)]
pub struct SkippedTail<T: ?Sized>(#[debug(skip)] pub T);

#[test]
fn unsized_tail_fields_work_for_summary_and_skip() {
    let owned = SizedView([Opaque("one".into()), Opaque("two".into())]);
    let view: &SizedView<[Opaque]> = &owned;
    assert_eq!(format!("{view:?}"), format!("SizedView({})", size(&view.0)));
    let owned = SkippedTail([Opaque("three".into())]);
    let hidden: &SkippedTail<[Opaque]> = &owned;
    assert_eq!(format!("{hidden:?}"), "SkippedTail(..)");
    assert_eq!(hidden.0[0].0, "three");
}

pub struct Trap<'a>(pub &'a Cell<usize>);

impl fmt::Debug for Trap<'_> {
    fn fmt(&self, _: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.set(self.0.get() + 1);
        panic!("the original field formatter must not run")
    }
}

impl Deref for Trap<'_> {
    type Target = str;

    fn deref(&self) -> &str {
        panic!("the original field dereference must not run")
    }
}

fn constant(_: &Trap<'_>) -> u8 {
    5
}

#[derive(ergonomics::Debug)]
pub struct Uninspected<'a> {
    #[debug(skip)]
    pub hidden: Trap<'a>,
    #[debug(summary = constant)]
    pub summarized: Trap<'a>,
}

#[test]
fn skip_and_summary_never_format_or_deref_the_original_values() {
    let calls = Cell::new(0);
    let value = Uninspected {
        hidden: Trap(&calls),
        summarized: Trap(&calls),
    };
    assert_eq!(format!("{value:?}"), "Uninspected { summarized: 5, .. }");
    assert_eq!(calls.get(), 0);
    assert_eq!(constant(&value.summarized), 5);
    assert!(core::ptr::eq(value.hidden.0, value.summarized.0));
}

pub trait Count {
    fn count(&self) -> usize;
}

impl Count for Opaque {
    fn count(&self) -> usize {
        self.0.len()
    }
}

#[derive(ergonomics::Debug)]
#[debug(bound())]
pub struct Authored<T: Count> {
    #[debug(summary = <T as Count>::count)]
    pub value: T,
}

#[test]
fn empty_bound_override_preserves_authored_declaration_requirements() {
    let value = Authored {
        value: Opaque("counted".into()),
    };
    assert_eq!(format!("{value:?}"), "Authored { value: 7 }");
    assert_eq!(value.value.count(), 7);
}

#[derive(ergonomics::Debug)]
#[debug(bound(T: Count))]
pub struct Explicit<T> {
    #[debug(summary = <T as Count>::count)]
    pub value: T,
}

#[test]
fn explicit_bounds_can_describe_summary_requirements_without_debug() {
    let value = Explicit {
        value: Opaque("four".into()),
    };
    assert_eq!(format!("{value:?}"), "Explicit { value: 4 }");
    assert_eq!(value.value.count(), 4);
}
