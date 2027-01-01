use std::cell::Cell;
use std::error::Error as StdError;
use std::rc::Rc;

#[derive(Debug)]
struct Tracked {
    value: Box<u8>,
    drops: Rc<Cell<usize>>,
}

impl Drop for Tracked {
    fn drop(&mut self) {
        self.drops.set(self.drops.get() + 1);
    }
}

#[derive(Debug, ergonomics::Error)]
#[error("tracked value")]
struct Wrapper(#[from(no_source)] Tracked);

#[test]
fn conversion_moves_a_non_clone_non_error_value_and_drops_it_once() {
    let drops = Rc::new(Cell::new(0));
    let value = Tracked {
        value: Box::new(21),
        drops: Rc::clone(&drops),
    };
    let allocation = value.value.as_ref() as *const u8;
    let error = Wrapper::from(value);
    assert_eq!(error.0.value.as_ref() as *const u8, allocation);
    assert_eq!(drops.get(), 0);
    assert!(error.source().is_none());
    drop(error);
    assert_eq!(drops.get(), 1);
}

#[test]
fn recovering_the_payload_does_not_drop_or_replace_it() {
    let drops = Rc::new(Cell::new(0));
    let value = Tracked {
        value: Box::new(34),
        drops: Rc::clone(&drops),
    };
    let allocation = value.value.as_ref() as *const u8;
    let Wrapper(value) = Wrapper::from(value);
    assert_eq!(value.value.as_ref() as *const u8, allocation);
    assert_eq!(drops.get(), 0);
    drop(value);
    assert_eq!(drops.get(), 1);
}

fn propagate(value: Tracked) -> Result<(), Wrapper> {
    Err(value)?;
    Ok(())
}

#[test]
fn question_mark_keeps_payload_ownership_until_the_outer_error_is_dropped() {
    let drops = Rc::new(Cell::new(0));
    let error = propagate(Tracked {
        value: Box::new(55),
        drops: Rc::clone(&drops),
    })
    .unwrap_err();
    assert_eq!(*error.0.value, 55);
    assert_eq!(drops.get(), 0);
    drop(error);
    assert_eq!(drops.get(), 1);
}
