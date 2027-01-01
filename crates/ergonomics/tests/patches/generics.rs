use std::marker::PhantomData;
use std::rc::Rc;

trait Source {
    type Item;
}

struct MoveOnly(u8);
struct Spec;

impl Source for Spec {
    type Item = MoveOnly;
}

#[derive(ergonomics::Patch)]
struct Record<'a, S: Source, const N: usize> {
    #[patch]
    item: S::Item,
    #[patch]
    bytes: [u8; N],
    retained: &'a str,
    marker: PhantomData<S>,
}

#[test]
fn associated_types_bounds_lifetimes_and_consts_need_no_clone_or_default() {
    let retained = String::from("retained");
    let patch: RecordPatch<'_, Spec, 4> = Default::default();
    assert!(patch.is_empty());
    let updated = patch.item(MoveOnly(9)).bytes([3; 4]).apply(Record {
        item: MoveOnly(1),
        bytes: [0; 4],
        retained: &retained,
        marker: PhantomData,
    });
    assert_eq!(updated.item.0, 9);
    assert_eq!(updated.bytes, [3; 4]);
    assert_eq!(updated.retained.as_ptr(), retained.as_ptr());
}

trait Policy {
    type Failure;
}

#[derive(ergonomics::Patch)]
#[patch(validate = Self::validate, error = <Self as Policy>::Failure)]
struct Defaults<T = MoveOnly, const N: usize = 2> {
    #[patch]
    count: usize,
    payload: T,
    bytes: [u8; N],
}

impl<T, const N: usize> Policy for Defaults<T, N> {
    type Failure = ();
}

impl<T, const N: usize> Defaults<T, N> {
    fn validate(&self) -> Result<(), ()> {
        if self.count <= N {
            Ok(())
        } else {
            Err(())
        }
    }
}

#[test]
fn owner_generic_defaults_and_qualified_self_error_types_remain_usable() {
    let patch: DefaultsPatch = Default::default();
    let rejected: DefaultsPatchError<MoveOnly, 2, ()> = patch
        .count(3)
        .try_apply(Defaults {
            count: 1,
            payload: MoveOnly(7),
            bytes: [4; 2],
        })
        .err()
        .expect("count exceeds the const limit");
    assert_eq!(rejected.original().payload.0, 7);
    assert_eq!(rejected.original().bytes, [4; 2]);
    let (original, patch, ()) = rejected.into_parts();
    let accepted = patch.count(2).try_apply(original).expect("corrected count");
    assert_eq!(accepted.count, 2);
}

#[derive(ergonomics::Patch)]
struct Node {
    #[patch]
    value: u8,
    #[patch]
    next: Option<Box<Self>>,
}

#[test]
fn recursive_self_in_a_selected_field_continues_to_mean_the_original_owner() {
    let next = Box::new(Node {
        value: 8,
        next: None,
    });
    let address = std::ptr::from_ref(next.as_ref());
    let updated = NodePatch::new().value(2).next(next).apply(Node {
        value: 1,
        next: None,
    });
    assert_eq!(updated.value, 2);
    assert_eq!(updated.next.as_ref().unwrap().value, 8);
    assert_eq!(
        std::ptr::from_ref(updated.next.as_deref().unwrap()),
        address
    );
}

trait Selected {
    type Value;
}

#[derive(ergonomics::Patch)]
struct Projection<S: Source> {
    #[patch]
    item: <Self as Selected>::Value,
    marker: PhantomData<S>,
}

impl<S: Source> Selected for Projection<S> {
    type Value = S::Item;
}

#[test]
fn qualified_self_in_selected_associated_types_is_normalized_to_the_owner() {
    let updated = ProjectionPatch::<Spec>::new()
        .item(MoveOnly(9))
        .apply(Projection {
            item: MoveOnly(1),
            marker: PhantomData,
        });
    assert_eq!(updated.item.0, 9);
}

#[derive(ergonomics::Patch)]
struct Local<T> {
    #[patch]
    count: usize,
    retained: Rc<T>,
}

fn assert_send_sync<T: Send + Sync>() {}

#[test]
fn protected_owner_fields_do_not_impose_their_auto_traits_on_a_patch() {
    assert_send_sync::<LocalPatch<Rc<MoveOnly>>>();
    let retained = Rc::new(Rc::new(MoveOnly(3)));
    let allocation = Rc::as_ptr(&retained);
    let updated = LocalPatch::new()
        .count(4)
        .apply(Local { count: 1, retained });
    assert_eq!(updated.count, 4);
    assert_eq!(Rc::as_ptr(&updated.retained), allocation);
    assert_eq!(updated.retained.0, 3);
}

trait ValidationPolicy {
    type Failure;
    fn validate<const EXTRA: usize>(&self) -> Result<(), Self::Failure>;
}

#[derive(ergonomics::Patch)]
#[patch(
    validate = <Self as ValidationPolicy>::validate::<1>,
    error = <Self as ValidationPolicy>::Failure,
)]
struct Qualified<const N: usize> {
    #[patch]
    value: usize,
}

impl<const N: usize> ValidationPolicy for Qualified<N> {
    type Failure = usize;

    fn validate<const EXTRA: usize>(&self) -> Result<(), usize> {
        if self.value <= N + EXTRA {
            Ok(())
        } else {
            Err(self.value)
        }
    }
}

impl<const N: usize> Qualified<N> {
    fn validate(&self) -> Result<(), usize> {
        Err(usize::MAX)
    }
}

#[test]
fn a_qualified_trait_validator_and_turbofish_select_the_authored_operation() {
    let original = Qualified::<3> { value: 1 };
    assert_eq!(original.validate(), Err(usize::MAX));
    let accepted = QualifiedPatch::new()
        .value(4)
        .try_apply(original)
        .expect("the trait validator includes its explicit extra allowance");
    assert_eq!(accepted.value, 4);
    let rejected = QualifiedPatch::new()
        .value(5)
        .try_apply(accepted)
        .err()
        .expect("the trait validator rejects the larger candidate");
    assert_eq!(*rejected.error(), 5);
    assert_eq!(rejected.original().value, 4);
}
