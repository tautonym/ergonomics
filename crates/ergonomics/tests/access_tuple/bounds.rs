use core::marker::PhantomData;
use ergonomics::Access;
use std::sync::Arc;

#[derive(Clone, Copy, Access)]
struct Constants<'a, const N: usize>(
    #[get(copy, const_fn, receiver = self, name = tag)] u8,
    #[get(const_fn, name = bytes)] &'a [u8; N],
    #[get(copy, const_fn, name = text)] &'a str,
);

const VALUE: Constants<'_, 3> = Constants(7, &[1, 2, 3], "literal");
const TAG: u8 = VALUE.tag();
const BYTES: &[u8; 3] = VALUE.bytes();
const TEXT: &str = VALUE.text();

#[test]
fn const_getters_keep_their_selected_receiver_signatures() {
    let read_tag: fn(Constants<'static, 3>) -> u8 = Constants::<'static, 3>::tag;
    let read_text: for<'s> fn(&'s Constants<'static, 3>) -> &'static str = Constants::text;
    assert_eq!(TAG, 7);
    assert_eq!(BYTES, &[1, 2, 3]);
    assert_eq!(TEXT, "literal");
    assert_eq!(read_tag(VALUE), 7);
    assert_eq!(read_text(&VALUE), "literal");
    assert_eq!(VALUE.0, 7);
}

#[test]
fn cloning_shared_storage_does_not_require_clone_on_the_payload() {
    struct Opaque(u8);
    #[derive(Access)]
    struct Shared<T>(#[get(clone, name = client)] Arc<T>);

    let shared = Shared(Arc::new(Opaque(5)));
    let clone = shared.client();
    assert!(Arc::ptr_eq(&clone, &shared.0));
    assert_eq!(clone.0, 5);
    assert_eq!(Arc::strong_count(&clone), 2);
}

#[test]
fn a_conditional_copy_getter_does_not_restrict_an_independent_borrow() {
    #[derive(Access)]
    struct Conditional<T>(
        #[get(copy, name = copied)] T,
        #[get(name = label)] &'static str,
    );

    let owner = Conditional(String::from("owned"), "readable");
    assert_eq!(owner.label(), &"readable");
    assert_eq!(owner.0, "owned");
    let copyable = Conditional(4_u8, "copied");
    assert_eq!(copyable.copied(), 4);
}

#[test]
fn unsized_tail_borrows_and_sized_instantiation_extracts() {
    #[derive(Access)]
    struct Tail<T: ?Sized>(
        u8,
        #[get(name = view)]
        #[into(name = into_inner)]
        T,
    );

    let tail = Tail(3, [5, 6, 7]);
    let view: &Tail<[u8]> = &tail;
    assert_eq!(view.0, 3);
    assert_eq!(view.view(), &[5, 6, 7]);
    assert!(core::ptr::eq(view.view(), &view.1));
    assert_eq!(tail.into_inner(), [5, 6, 7]);
}

#[test]
fn copying_a_stored_reference_preserves_its_original_lifetime() {
    #[derive(Access)]
    struct Borrowed<'a>(String, #[get(copy, name = text)] &'a str);

    let input = String::from("retained");
    let text = {
        let owner = Borrowed("temporary owner".into(), input.as_str());
        assert_eq!(owner.0, "temporary owner");
        owner.text()
    };
    assert_eq!(text, input);
}

#[test]
fn associated_field_types_and_recursive_self_keep_owner_scope() {
    trait Model {
        type Item;
    }
    struct Text;
    impl Model for Text {
        type Item = String;
    }
    #[derive(Access)]
    struct Projected<M: Model>(
        PhantomData<M>,
        #[get(name = inner)]
        #[into(name = into_inner)]
        M::Item,
    );
    #[derive(Access)]
    struct Node(
        #[get(name = next)]
        #[into(name = into_next)]
        Option<Box<Self>>,
    );

    let projected = Projected::<Text>(PhantomData, String::from("field"));
    assert!(core::ptr::eq(projected.inner(), &projected.1));
    assert_eq!(projected.into_inner(), "field");
    let node = Node(Some(Box::new(Node(None))));
    assert!(node.next().as_ref().unwrap().next().is_none());
    assert!(node.into_next().unwrap().into_next().is_none());
}
