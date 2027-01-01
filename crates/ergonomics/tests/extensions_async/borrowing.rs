use std::ops::Range;

use super::support::{finish, SuspendOnce};

#[ergonomics::extension(TextExt)]
impl str {
    async fn trimmed(&self) -> &str {
        SuspendOnce::new().await;
        self.trim()
    }
}

#[test]
fn shared_output_borrows_the_original_unsized_receiver() {
    let text = String::from("  borrowed text  ");
    let output = finish(text.as_str().trimmed());
    assert_eq!(output, "borrowed text");
    assert_eq!(output.as_ptr(), text[2..].as_ptr());
}

#[ergonomics::extension(BufferExt)]
impl Vec<u8> {
    async fn window(&mut self, range: Range<usize>) -> &mut [u8] {
        SuspendOnce::new().await;
        &mut self[range]
    }
}

#[test]
fn mutable_output_is_a_view_into_the_original_receiver() {
    let mut bytes = vec![1, 2, 3, 4];
    let window = finish(bytes.window(1..3));
    window.copy_from_slice(&[7, 8]);
    assert_eq!(bytes, [1, 7, 8, 4]);
}

#[ergonomics::extension(TagExt)]
impl u8 {
    async fn tag<'tag>(&self, label: &'tag str) -> &'tag str {
        SuspendOnce::new().await;
        label
    }
}

#[test]
fn a_completed_output_can_outlive_the_independent_receiver_borrow() {
    let label = String::from("independent");
    let output = {
        let number = 5_u8;
        finish(number.tag(&label))
    };
    assert_eq!(output.as_ptr(), label.as_ptr());
}

#[ergonomics::extension(StoredExt)]
impl<'data, T: ?Sized + 'data> &'data T {
    async fn stored(&self) -> &'data T {
        SuspendOnce::new().await;
        self
    }
}

#[test]
fn stored_borrow_outlives_the_temporary_receiver_with_authored_outlives_bound() {
    let data = String::from("stored");
    let output = {
        let receiver = data.as_str();
        finish(StoredExt::stored(&receiver))
    };
    assert_eq!(output.as_ptr(), data.as_ptr());
}

#[ergonomics::extension(ArrayBorrowExt)]
impl<T, const N: usize> [T; N] {
    async fn first<'call>(&'call self) -> Option<&'call T>
    where
        T: 'call,
    {
        SuspendOnce::new().await;
        self.as_slice().first()
    }
}

struct NoTraits(u8);

#[test]
fn generic_borrowed_output_uses_the_authored_method_outlives_bound() {
    let values = [NoTraits(7), NoTraits(9)];
    let first = finish(ArrayBorrowExt::first(&values)).unwrap();
    assert_eq!(first.0, 7);
    assert!(std::ptr::eq(first, &values[0]));
}

#[test]
fn empty_generic_array_preserves_the_optional_borrowed_result() {
    let values: [NoTraits; 0] = [];
    assert!(finish(ArrayBorrowExt::first(&values)).is_none());
}
