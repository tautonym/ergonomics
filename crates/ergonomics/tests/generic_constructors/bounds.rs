trait Policy {
    type Item;
    const LIMIT: usize;
}

struct Bucket<T> {
    value: T,
    limit: usize,
}

impl<T> Policy for Bucket<T> {
    type Item = T;
    const LIMIT: usize = 6;
}

#[ergonomics::builder]
impl<T> Bucket<T>
where
    Self: Policy<Item = T>,
{
    #[builder]
    fn new<U>(value: U, #[builder(default = Self::LIMIT)] limit: usize) -> Self
    where
        U: Into<<Self as Policy>::Item>,
    {
        Self {
            value: value.into(),
            limit,
        }
    }
}

#[test]
fn cross_bounds_and_self_projections_keep_the_actual_owner() {
    let bucket = Bucket::<u64>::builder::<u16>().value(9).build();
    assert_eq!(bucket.value, 9);
    assert_eq!(bucket.limit, 6);
}

struct Sequence<T> {
    values: Vec<T>,
    declared: usize,
}

#[ergonomics::builder]
impl<T> Sequence<T> {
    #[builder]
    fn new<I>(items: I) -> Self
    where
        I: IntoIterator<Item = T>,
        I::IntoIter: ExactSizeIterator,
    {
        let iterator = items.into_iter();
        let declared = iterator.len();
        Self {
            values: iterator.collect(),
            declared,
        }
    }
}

#[test]
fn associated_type_bounds_connect_owner_and_method_generics() {
    let sequence = Sequence::builder()
        .items([String::from("one"), String::from("two")])
        .build();
    assert_eq!(sequence.declared, 2);
    assert_eq!(sequence.values, ["one", "two"]);
}

mod model {
    pub struct Bag<T>(pub T);
}

#[ergonomics::builder]
impl<T> model::Bag<Vec<T>> {
    #[builder]
    fn new<U, F>(items: Vec<U>, transform: F) -> Self
    where
        F: FnMut(U) -> T,
    {
        Self(items.into_iter().map(transform).collect())
    }
}

#[test]
fn qualified_specialized_owner_retains_its_method_generic_mapping() {
    struct NotClone(usize);
    let bag: model::Bag<Vec<NotClone>> = model::Bag::builder()
        .transform(|text: String| NotClone(text.len()))
        .items(vec![String::from("moved")])
        .build();
    assert_eq!(bag.0[0].0, 5);
}

struct Counter(u32);

#[ergonomics::builder]
impl Counter {
    #[builder]
    fn new<T: Into<u32>>(value: T) -> Self {
        Self(value.into())
    }

    #[builder]
    fn add<T>(&mut self, value: T) -> u32
    where
        T: Into<u32>,
    {
        self.0 += value.into();
        self.0
    }
}

#[test]
fn generic_constructor_and_method_builders_share_an_impl() {
    let mut counter = Counter::builder::<u8>().value(3).build();
    let result = counter.add_builder::<u16>().value(4).call();
    assert_eq!(result, 7);
    assert_eq!(counter.0, 7);
}

pub struct Qualified<T>(pub T);

#[ergonomics::builder]
impl super::bounds::Qualified<std::string::String> {
    #[builder]
    fn new<String: Into<std::string::String>>(value: String) -> Self {
        Self(value.into())
    }
}

#[test]
fn qualified_owner_type_arguments_allow_distinct_method_type_names() {
    let owner = Qualified::builder().value("qualified").build();
    assert_eq!(owner.0, "qualified");
}

const CAPACITY: usize = 2;
struct Fixed<const N: usize>(usize);

#[ergonomics::builder]
impl Fixed<{ super::bounds::CAPACITY }> {
    #[builder]
    fn new<const CAPACITY: usize>() -> Self {
        Self(CAPACITY)
    }
}

#[test]
fn qualified_owner_const_arguments_keep_their_identity_when_method_consts_match() {
    let value = Fixed::<2>::builder::<9>().build();
    assert_eq!(value.0, 9);
}
