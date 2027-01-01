fn twelve(value: &u8) -> Result<(), &'static str> {
    if *value == 12 {
        Ok(())
    } else {
        Err("expected field twelve")
    }
}

#[derive(ergonomics::Validate)]
#[validate(error = &'static str)]
struct Tuple(
    u8,
    u8,
    u8,
    u8,
    u8,
    u8,
    u8,
    u8,
    u8,
    u8,
    u8,
    u8,
    #[validate(twelve)] u8,
);

#[test]
fn tuple_indexes_include_unselected_fields_and_multiple_digits() {
    let tuple = Tuple(0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12);
    assert!(tuple.validate().is_ok());
    let Tuple(a, b, c, d, e, f, g, h, i, j, k, l, m) = tuple;
    assert_eq!(
        [a, b, c, d, e, f, g, h, i, j, k, l, m],
        [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]
    );
}

fn ten(value: &u8) -> Result<(), &'static str> {
    if *value == 10 {
        Ok(())
    } else {
        Err("expected ten")
    }
}

fn twenty(value: &u8) -> Result<(), &'static str> {
    if *value == 20 {
        Ok(())
    } else {
        Err("expected twenty")
    }
}

#[derive(ergonomics::Validate)]
#[validate(error = &'static str)]
struct Filtered(
    #[cfg(any())] MissingType,
    #[validate(ten)] u8,
    #[cfg_attr(all(), validate(twenty))] u8,
);

#[test]
fn compiler_filtered_layouts_use_the_remaining_field_positions() {
    assert!(Filtered(10, 20).validate().is_ok());
    assert_eq!(Filtered(20, 10).validate(), Err("expected ten"));
}

#[derive(ergonomics::Validate)]
#[validate(error = &'static str, check(unit))]
struct Unit;

fn unit(_: &Unit) -> Result<(), &'static str> {
    Err("unit")
}

#[derive(ergonomics::Validate)]
#[validate(error = &'static str, check(empty_named))]
struct EmptyNamed {}

fn empty_named(_: &EmptyNamed) -> Result<(), &'static str> {
    Err("empty named")
}

#[derive(ergonomics::Validate)]
#[validate(error = &'static str, check(empty_tuple))]
struct EmptyTuple();

fn empty_tuple(_: &EmptyTuple) -> Result<(), &'static str> {
    Err("empty tuple")
}

#[test]
fn empty_struct_forms_can_select_record_checks() {
    assert_eq!(Unit.validate(), Err("unit"));
    assert_eq!((EmptyNamed {}).validate(), Err("empty named"));
    assert_eq!(EmptyTuple().validate(), Err("empty tuple"));
}

trait ErrorPolicy {
    type Error;
}

#[derive(ergonomics::Validate)]
#[validate(error = <Self as ErrorPolicy>::Error, check(Self::check))]
struct SelfPaths(u8);

impl ErrorPolicy for SelfPaths {
    type Error = &'static str;
}

impl SelfPaths {
    fn check(&self) -> Result<(), <Self as ErrorPolicy>::Error> {
        if self.0 == 1 {
            Ok(())
        } else {
            Err("different owner")
        }
    }
}

#[test]
fn self_paths_stay_in_the_original_owner_scope() {
    assert!(SelfPaths(1).validate().is_ok());
    assert_eq!(SelfPaths(2).validate(), Err("different owner"));
}
