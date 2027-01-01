use super::support::Tracked;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

struct Owner {
    tracked: Tracked,
    total: usize,
}

#[ergonomics::builder]
impl Owner {
    #[builder]
    fn transfer(self, item: Tracked) -> (Tracked, Tracked) {
        (self.tracked, item)
    }

    #[builder]
    fn grow(mut self, amount: usize) -> Self {
        self.total += amount;
        self
    }

    #[builder]
    fn add(&mut self, amount: usize) -> usize {
        self.total += amount;
        self.total
    }

    #[builder]
    fn total(&self) -> usize {
        self.total
    }
}

fn owner(drops: &Arc<AtomicUsize>) -> Owner {
    Owner {
        tracked: Tracked {
            drops: drops.clone(),
        },
        total: 2,
    }
}

#[test]
fn unfinished_consuming_builder_drops_receiver_and_inputs_once() {
    let drops = Arc::new(AtomicUsize::new(0));
    let builder = owner(&drops).transfer_builder().item(Tracked {
        drops: drops.clone(),
    });
    assert_eq!(drops.load(Ordering::SeqCst), 0);
    drop(builder);
    assert_eq!(drops.load(Ordering::SeqCst), 2);
}

#[test]
fn consuming_completion_moves_values_without_clone_bounds() {
    let drops = Arc::new(AtomicUsize::new(0));
    let output = owner(&drops)
        .transfer_builder()
        .item(Tracked {
            drops: drops.clone(),
        })
        .call();
    assert_eq!(drops.load(Ordering::SeqCst), 0);
    drop(output);
    assert_eq!(drops.load(Ordering::SeqCst), 2);
}

#[test]
fn mut_self_keeps_authored_mutability_and_self_result() {
    let drops = Arc::new(AtomicUsize::new(0));
    let output = owner(&drops).grow_builder().amount(7).call();
    assert_eq!(output.total, 9);
    assert_eq!(drops.load(Ordering::SeqCst), 0);
    drop(output);
    assert_eq!(drops.load(Ordering::SeqCst), 1);
}

#[test]
fn abandoning_mutable_and_shared_builders_releases_borrows() {
    let drops = Arc::new(AtomicUsize::new(0));
    let mut owner = owner(&drops);
    drop(owner.add_builder().amount(9));
    assert_eq!(owner.total, 2);
    owner.total = 5;
    let first = owner.total_builder();
    let second = owner.total_builder();
    assert_eq!(first.call(), 5);
    assert_eq!(second.call(), 5);
    assert_eq!(owner.add_builder().amount(4).call(), 9);
    assert_eq!(drops.load(Ordering::SeqCst), 0);
}

struct Droppable {
    value: Vec<u8>,
    drops: Arc<AtomicUsize>,
}
impl Drop for Droppable {
    fn drop(&mut self) {
        self.drops.fetch_add(1, Ordering::SeqCst);
    }
}
#[ergonomics::builder]
impl Droppable {
    #[builder]
    fn finish(mut self) -> Vec<u8> {
        std::mem::take(&mut self.value)
    }
}

#[test]
fn consuming_an_owner_with_drop_preserves_its_authored_destructor() {
    let drops = Arc::new(AtomicUsize::new(0));
    let value = vec![1, 2, 3];
    let pointer = value.as_ptr();
    let result = Droppable {
        value,
        drops: drops.clone(),
    }
    .finish_builder()
    .call();
    assert_eq!(result.as_ptr(), pointer);
    assert_eq!(drops.load(Ordering::SeqCst), 1);
}
