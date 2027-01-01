trait InputPolicy {
    type Input;
    type Error;
    const LIMIT: usize;
    fn normalize(input: Self::Input) -> Result<Self::Input, Self::Error>;
}

struct Selection<T> {
    items: Vec<T>,
    limit: usize,
}

impl<T> InputPolicy for Selection<T> {
    type Input = Vec<T>;
    type Error = Vec<T>;
    const LIMIT: usize = 4;

    fn normalize(mut input: Self::Input) -> Result<Self::Input, Self::Error> {
        if input.is_empty() {
            Err(input)
        } else {
            input.reverse();
            Ok(input)
        }
    }
}

#[ergonomics::builder]
impl<T> Selection<T>
where
    Self: InputPolicy<Input = Vec<T>, Error = Vec<T>>,
{
    const DEFAULT_LIMIT: usize = <Self as InputPolicy>::LIMIT;

    #[builder]
    fn checked(
        input: <Self as InputPolicy>::Input,
        #[builder(default = {
            struct Local;
            impl Local {
                fn new() -> Self { Self }
                fn count(&self) -> usize { 2 }
            }
            Self::DEFAULT_LIMIT + Local::new().count()
        })]
        limit: usize,
    ) -> Result<Self, <Self as InputPolicy>::Error> {
        let items = Self::normalize(input)?;
        Ok(Self { items, limit })
    }
}

#[test]
fn self_associated_types_bounds_and_defaults_use_the_actual_owner() {
    let value = Selection::builder()
        .input(vec![1, 2, 3])
        .build()
        .expect("nonempty");
    assert_eq!(value.items, [3, 2, 1]);
    assert_eq!(value.limit, 6);

    let explicit = Selection::builder()
        .input(vec![9])
        .limit(11)
        .build()
        .expect("nonempty");
    assert_eq!(explicit.limit, 11);
}

#[test]
fn self_associated_error_type_preserves_the_rejected_allocation() {
    let input = Vec::<u8>::with_capacity(16);
    let allocation = input.as_ptr();
    let failure = Selection::builder()
        .input(input)
        .build()
        .err()
        .expect("empty selection");
    assert_eq!(failure.as_ptr(), allocation);
    assert_eq!(failure.capacity(), 16);
}

mod model {
    pub struct Store<T> {
        pub value: T,
        pub generation: u8,
    }
}

#[ergonomics::builder]
impl<T> model::Store<Vec<T>> {
    const GENERATION: u8 = 2;

    #[builder]
    fn collected(
        items: Vec<T>,
        #[builder(default = Self::GENERATION)] generation: u8,
    ) -> model::Store<Vec<T>> {
        Self {
            value: items,
            generation,
        }
    }
}

#[test]
fn qualified_specialized_owner_and_explicit_return_keep_the_actual_type() {
    struct NoClone(u8);
    let input = vec![NoClone(8)];
    let allocation = input.as_ptr();
    let value = model::Store::<Vec<NoClone>>::builder().items(input).build();
    assert_eq!(value.value.as_ptr(), allocation);
    assert_eq!(value.value[0].0, 8);
    assert_eq!(value.generation, 2);
}

struct Mapper<'a, F> {
    source: &'a str,
    mapper: F,
    size: usize,
}

fn nonempty(value: &str) -> bool {
    !value.is_empty()
}

#[ergonomics::builder]
impl<'a, F> Mapper<'a, F>
where
    F: Fn(&str) -> usize,
{
    #[builder]
    fn new(
        text: &'a str,
        mapper: F,
        gate: &'a dyn Fn(&str) -> bool,
        #[builder(default = nonempty)] validator: fn(&str) -> bool,
    ) -> Result<Self, &'a str> {
        if !validator(text) || !gate(text) {
            return Err(text);
        }
        let size = mapper(text);
        Ok(Self {
            source: text,
            mapper,
            size,
        })
    }
}

#[test]
fn locally_quantified_callable_lifetime_elision_is_preserved() {
    let input = String::from("hello");
    let gate = |text: &str| text.len() < 10;
    let value = Mapper::builder()
        .text(input.as_str())
        .mapper(str::len)
        .gate(&gate)
        .build()
        .expect("valid text");
    assert!(std::ptr::eq(value.source, input.as_str()));
    assert_eq!(value.size, 5);
    assert_eq!((value.mapper)("other"), 5);
}
