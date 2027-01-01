struct Batch<T, const N: usize> {
    values: Vec<T>,
    limit: usize,
}

#[ergonomics::builder]
impl<T, const N: usize> Batch<T, N> {
    #[builder]
    fn new(
        values: impl IntoIterator<Item = T>,
        mut accept: impl FnMut(&T) -> bool,
        #[builder(default = N)] limit: usize,
    ) -> Result<Self, T> {
        let mut accepted = Vec::new();
        for value in values.into_iter().take(limit) {
            if !accept(&value) {
                return Err(value);
            }
            accepted.push(value);
        }
        Ok(Self {
            values: accepted,
            limit,
        })
    }
}

#[test]
fn owner_type_and_const_arguments_stay_on_the_owner() {
    let batch = Batch::<u16, 2>::builder()
        .accept(|value| *value > 0)
        .values([1, 2, 3])
        .build()
        .unwrap();
    assert_eq!(batch.values, [1, 2]);
    assert_eq!(batch.limit, 2);
}

#[test]
fn owner_types_are_inferred_from_anonymous_iterator_items() {
    let batch: Batch<u8, 4> = Batch::builder()
        .values([7, 8])
        .accept(|value| *value < 9)
        .limit(1)
        .build()
        .unwrap();
    assert_eq!(batch.values, [7]);
    assert_eq!(batch.limit, 1);
}

mod model {
    pub struct Store<T>(pub T);
}

#[ergonomics::builder]
impl<T> model::Store<Vec<T>> {
    #[builder]
    fn collected(values: impl IntoIterator<Item = T>) -> model::Store<Vec<T>> {
        Self(values.into_iter().collect())
    }
}

#[test]
fn qualified_specialized_owners_preserve_non_clone_values() {
    struct NoClone(u8);
    let store = model::Store::<Vec<NoClone>>::builder()
        .values([NoClone(4), NoClone(5)])
        .build();
    assert_eq!(
        store.0.iter().map(|value| value.0).collect::<Vec<_>>(),
        [4, 5]
    );
}

trait Policy {
    type Item;
    type Error;
    const LIMIT: usize;
}

struct Selection(Vec<u8>);

impl Policy for Selection {
    type Item = u8;
    type Error = u8;
    const LIMIT: usize = 2;
}

#[ergonomics::builder]
impl Selection
where
    Self: Policy<Item = u8, Error = u8>,
{
    #[builder]
    fn new(
        items: impl IntoIterator<Item = <Self as Policy>::Item>,
        accept: impl Fn(<Self as Policy>::Item) -> bool,
        #[builder(default = Self::LIMIT)] limit: usize,
    ) -> Result<Self, <Self as Policy>::Error> {
        let mut values = Vec::new();
        for item in items.into_iter().take(limit) {
            if !accept(item) {
                return Err(item);
            }
            values.push(item);
        }
        Ok(Self(values))
    }
}

#[test]
fn self_associated_types_bounds_and_constants_refer_to_the_owner() {
    let selected = Selection::builder()
        .items([1, 2, 3])
        .accept(|value| value < 3)
        .build()
        .unwrap();
    assert_eq!(selected.0, [1, 2]);
    assert_eq!(
        Selection::builder()
            .items([3])
            .accept(|value| value < 3)
            .build()
            .err(),
        Some(3)
    );
}

struct Seed(String);

impl From<String> for Seed {
    fn from(value: String) -> Self {
        Self(value)
    }
}

#[ergonomics::builder]
impl Seed {
    #[builder]
    fn new(value: impl Into<Self>) -> Self {
        value.into()
    }
}

#[test]
fn self_in_an_anonymous_conversion_bound_is_normalized() {
    assert_eq!(
        Seed::builder().value(String::from("seed")).build().0,
        "seed"
    );
}
