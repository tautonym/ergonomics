use core::cell::Cell;
use ergonomics_reference::validated_batch::Batch;
use std::rc::Rc;

#[test]
fn successful_construction_and_extraction_retain_allocation_and_order() {
    struct Payload(String);

    let mut values = Vec::with_capacity(8);
    values.push(Payload("first".into()));
    values.push(Payload("second".into()));
    let pointer = values.as_ptr();
    let capacity = values.capacity();
    let batch = Batch::new(values).unwrap();
    assert_eq!(batch.items().as_ptr(), pointer);
    assert_eq!(batch.items()[0].0, "first");
    assert_eq!(batch.items()[1].0, "second");
    let values = batch.into_inner();
    assert_eq!(values.as_ptr(), pointer);
    assert_eq!(values.capacity(), capacity);
    assert_eq!(values.len(), 2);
}

#[test]
fn reading_and_extracting_do_not_drop_or_clone_elements() {
    struct Tracked(Rc<Cell<usize>>);
    impl Drop for Tracked {
        fn drop(&mut self) {
            self.0.set(self.0.get() + 1);
        }
    }

    let drops = Rc::new(Cell::new(0));
    let batch = Batch::new(vec![Tracked(drops.clone()), Tracked(drops.clone())]).unwrap();
    assert_eq!(batch.items().len(), 2);
    assert_eq!(drops.get(), 0);
    let values = batch.into_inner();
    assert_eq!(drops.get(), 0);
    drop(values);
    assert_eq!(drops.get(), 2);
}

#[test]
fn borrowed_elements_keep_the_callers_lifetime() {
    let first = String::from("first");
    let second = String::from("second");
    let values = {
        let batch = Batch::new(vec![first.as_str(), second.as_str()]).unwrap();
        assert_eq!(batch.items(), &["first", "second"]);
        batch.into_inner()
    };
    assert_eq!(values[0].as_ptr(), first.as_ptr());
    assert_eq!(values[1].as_ptr(), second.as_ptr());
}

#[test]
fn an_owned_batch_drops_its_elements_once() {
    struct Tracked(Rc<Cell<usize>>);
    impl Drop for Tracked {
        fn drop(&mut self) {
            self.0.set(self.0.get() + 1);
        }
    }

    let drops = Rc::new(Cell::new(0));
    let batch = Batch::new(vec![Tracked(drops.clone())]).unwrap();
    assert_eq!(batch.items().len(), 1);
    drop(batch);
    assert_eq!(drops.get(), 1);
}
