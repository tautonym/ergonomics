#[derive(ergonomics::Validated, ergonomics::Value)]
#[validated(validate(Self::check), error = &'static str)]
#[value(into_inner)]
struct Batch<T = u8, const N: usize = 2> {
    values: [T; N],
}

impl<T, const N: usize> Batch<T, N> {
    fn check(_: &[T; N]) -> Result<(), &'static str> {
        if N == 0 {
            Err("empty array")
        } else {
            Ok(())
        }
    }
}

#[test]
fn owner_and_rejection_preserve_type_and_const_defaults() {
    let batch: Batch = Batch::new([3, 5]).unwrap();
    assert_eq!(batch.into_inner(), [3_u8, 5]);
    let rejection: BatchRejection<u16, 0> = Batch::new([]).err().unwrap();
    assert_eq!(rejection.value(), &[]);
    let _: (&[u16; 0], &&'static str) = (rejection.value(), rejection.error());
    assert_eq!(*rejection.error(), "empty array");
}

trait Model {
    type Stored;
    type Failure;
}

struct Bytes;

impl Model for Bytes {
    type Stored = Vec<u8>;
    type Failure = ();
}

#[derive(ergonomics::Validated, ergonomics::Value)]
#[validated(validate(Self::check), error = <Self as Model>::Failure)]
#[value(into_inner)]
struct Projected<T: Model>(T::Stored);

impl<T: Model> Model for Projected<T> {
    type Stored = T::Stored;
    type Failure = T::Failure;
}

impl<T: Model> Projected<T> {
    fn check(_: &T::Stored) -> Result<(), T::Failure> {
        Ok(())
    }
}

#[test]
fn projected_inner_and_owner_self_error_are_preserved() {
    let value = Projected::<Bytes>::new(vec![1, 2, 3]).unwrap();
    assert_eq!(value.into_inner(), [1, 2, 3]);
    let _: Option<ProjectedRejection<Bytes>> = None;
}

trait Permitted {}

#[derive(ergonomics::Validated, ergonomics::Value)]
#[validated(validate(Self::check), error = ())]
#[value(into_inner)]
struct Bounded<T>(T)
where
    Self: Permitted;

impl<T> Permitted for Bounded<T> {}

impl<T> Bounded<T> {
    fn check(_: &T) -> Result<(), ()> {
        Ok(())
    }
}

#[test]
fn self_in_owner_where_clause_refers_to_owner_in_rejection() {
    let value = Bounded::new(String::from("owned")).unwrap();
    assert_eq!(value.into_inner(), "owned");
    let _: Option<BoundedRejection<String>> = None;
}

#[derive(ergonomics::Validated, ergonomics::Value)]
#[validated(validate(Self::check), error = ())]
#[value(into_inner)]
struct Chain(Option<Box<Self>>);

impl Chain {
    fn check(_: &Option<Box<Self>>) -> Result<(), ()> {
        Ok(())
    }
}

#[test]
fn self_in_inner_type_remains_the_wrapper() {
    let leaf = Chain::new(None).unwrap();
    let parent = Chain::new(Some(Box::new(leaf))).unwrap();
    assert!(parent.into_inner().unwrap().into_inner().is_none());
    let _: Option<ChainRejection> = None;
}

trait Rule {
    fn check(value: &u8) -> Result<(), &'static str>;
}

struct Even;

impl Rule for Even {
    fn check(value: &u8) -> Result<(), &'static str> {
        if value.is_multiple_of(2) {
            Ok(())
        } else {
            Err("odd")
        }
    }
}

#[derive(ergonomics::Validated, ergonomics::Value)]
#[validated(validate(<Even as Rule>::check), error = &'static str)]
#[value(into_inner)]
struct Qualified(u8);

#[test]
fn explicitly_qualified_function_paths_work() {
    assert_eq!(Qualified::new(2).unwrap().into_inner(), 2);
    assert_eq!(*Qualified::new(3).err().unwrap().error(), "odd");
}

#[derive(ergonomics::Validated, ergonomics::Value)]
#[validated(validate(Self::check), error = ())]
#[value(into_inner)]
struct Fresh<__ErgonomicsValidationError0, const N: usize> {
    __ergonomics_value0: [__ErgonomicsValidationError0; N],
}

impl<T, const N: usize> Fresh<T, N> {
    fn check(_: &[T; N]) -> Result<(), ()> {
        Ok(())
    }
}

#[test]
fn declared_generic_names_do_not_collide_with_generated_parameters() {
    assert_eq!(Fresh::new([7_u8, 8]).unwrap().into_inner(), [7, 8]);
}

mod const_shadow {
    pub struct N;

    #[derive(ergonomics::Validated, ergonomics::Value)]
    #[validated(validate(Self::check), error = ())]
    #[value(into_inner)]
    pub struct Array<const N: usize>([u8; N]);

    impl<const N: usize> Array<{ N }> {
        fn check(_: &[u8; N]) -> Result<(), ()> {
            Ok(())
        }
    }
}

#[test]
fn generated_const_arguments_are_unambiguous_with_a_same_named_type() {
    let _type_name = const_shadow::N;
    assert_eq!(const_shadow::Array::new([9]).unwrap().into_inner(), [9]);
}
