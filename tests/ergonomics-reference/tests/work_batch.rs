use std::cell::Cell;
use std::rc::Rc;

use ergonomics_reference::work_batch::WorkBatch;

#[test]
fn label_and_authored_size_hint_follow_the_remaining_work() {
    let mut batch = WorkBatch::new("emails", vec![10, 20, 30]);
    assert_eq!(batch.label(), "emails");
    assert_eq!(batch.size_hint(), (3, Some(3)));
    assert_eq!(batch.next(), Some(10));
    assert_eq!(batch.label(), "emails");
    assert_eq!(batch.size_hint(), (2, Some(2)));
    assert_eq!(batch.len(), 2);
}

#[test]
fn front_back_and_skip_operations_share_one_cursor() {
    let mut batch = WorkBatch::new("orders", vec![10, 20, 30, 40, 50]);
    assert_eq!(batch.next(), Some(10));
    assert_eq!(batch.nth(1), Some(30));
    assert_eq!(batch.next_back(), Some(50));
    assert_eq!(batch.len(), 1);
    assert_eq!(batch.collect::<Vec<_>>(), vec![40]);
}

#[test]
fn default_trait_methods_compose_with_generated_operations() {
    let batch = WorkBatch::new("jobs", vec![1, 2, 3, 4, 5]);
    let even = batch.filter(|value| value % 2 == 0).map(|value| value * 10);
    assert_eq!(even.collect::<Vec<_>>(), vec![20, 40]);
    assert_eq!(WorkBatch::new("sum", vec![2, 3, 5]).sum::<u32>(), 10);
}

#[test]
fn exhausted_batches_keep_their_authored_fused_contract() {
    fn assert_fused<T: std::iter::FusedIterator>(_: &T) {}

    let mut batch = WorkBatch::new("empty", Vec::<u8>::new());
    assert_fused(&batch);
    assert_eq!(batch.next(), None);
    assert_eq!(batch.next_back(), None);
    assert_eq!(batch.nth(3), None);
    assert_eq!(batch.next(), None);
    assert_eq!(batch.size_hint(), (0, Some(0)));
}

struct Job {
    id: u8,
    dropped: Rc<Cell<usize>>,
}

impl Drop for Job {
    fn drop(&mut self) {
        self.dropped.set(self.dropped.get() + 1);
    }
}

#[test]
fn move_only_jobs_drop_once_after_consumption_or_batch_disposal() {
    let dropped = Rc::new(Cell::new(0));
    let jobs = (1..=3).map(|id| Job {
        id,
        dropped: Rc::clone(&dropped),
    });
    let mut batch = WorkBatch::new("jobs", jobs.collect());
    let first = batch.next().unwrap();
    assert_eq!(first.id, 1);
    assert_eq!(dropped.get(), 0);
    drop(batch);
    assert_eq!(dropped.get(), 2);
    drop(first);
    assert_eq!(dropped.get(), 3);
}

#[test]
fn trait_objects_use_the_authored_iterator_interfaces() {
    let mut batch = WorkBatch::new("jobs", vec![1, 2, 3]);
    let work: &mut dyn DoubleEndedIterator<Item = u8> = &mut batch;
    assert_eq!(work.next(), Some(1));
    assert_eq!(work.next_back(), Some(3));
    let remaining: &dyn ExactSizeIterator<Item = u8> = &batch;
    assert_eq!(remaining.len(), 1);
    assert_eq!(batch.next(), Some(2));
}
